// Thin client for the Moodle Mobile web service (the REST API the official
// Moodle app uses). Works on any Moodle site with "enablemobilewebservice" on.
//
// Docs: https://moodledev.io/docs/apis/subsystems/external/functions

const SERVICE = 'moodle_mobile_app';

class MoodleError extends Error {
  constructor(message, code) {
    super(message);
    this.name = 'MoodleError';
    this.code = code;
  }
}

function normalizeSiteUrl(input) {
  let url = String(input || '').trim();
  if (!url) throw new MoodleError('Enter a site address.', 'nosite');
  if (!/^https?:\/\//i.test(url)) url = `https://${url}`;
  const parsed = new URL(url);
  // Strip trailing slashes and any login page the user may have pasted.
  return `${parsed.origin}${parsed.pathname.replace(/\/(login\/index\.php)?\/*$/, '')}`;
}

// Moodle REST expects PHP-style form encoding: arr[0]=1&obj[key]=v
function flatten(params, prefix = '', out = new URLSearchParams()) {
  for (const [key, value] of Object.entries(params)) {
    if (value === undefined || value === null) continue;
    const name = prefix ? `${prefix}[${key}]` : key;
    if (typeof value === 'object') flatten(value, name, out);
    else out.append(name, typeof value === 'boolean' ? (value ? '1' : '0') : String(value));
  }
  return out;
}

async function postForm(url, body) {
  let res;
  try {
    res = await fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body,
    });
  } catch (err) {
    throw new MoodleError(`Could not reach ${new URL(url).host}: ${err.cause?.code || err.message}`, 'network');
  }
  const text = await res.text();
  let data;
  try {
    data = JSON.parse(text);
  } catch {
    throw new MoodleError(`Unexpected response from server (HTTP ${res.status}). Is this a Moodle site?`, 'badresponse');
  }
  if (data && (data.exception || data.errorcode || data.error)) {
    throw new MoodleError(data.message || data.error || 'Moodle returned an error.', data.errorcode || 'moodleerror');
  }
  return data;
}

class MoodleClient {
  constructor(siteUrl, token = null) {
    this.siteUrl = normalizeSiteUrl(siteUrl);
    this.token = token;
  }

  async login(username, password) {
    const data = await postForm(
      `${this.siteUrl}/login/token.php`,
      new URLSearchParams({ username, password, service: SERVICE }),
    );
    if (!data.token) throw new MoodleError('Login failed: no token returned.', 'notoken');
    this.token = data.token;
    return this.token;
  }

  async call(wsfunction, params = {}) {
    if (!this.token) throw new MoodleError('Not logged in.', 'invalidtoken');
    const body = flatten(params);
    body.set('wstoken', this.token);
    body.set('wsfunction', wsfunction);
    body.set('moodlewsrestformat', 'json');
    return postForm(`${this.siteUrl}/webservice/rest/server.php`, body);
  }

  getSiteInfo() {
    return this.call('core_webservice_get_site_info');
  }

  async getCourses() {
    const data = await this.call('core_course_get_enrolled_courses_by_timeline_classification', {
      classification: 'inprogress',
      limit: 0,
      sort: 'fullname',
    });
    return data.courses.map((c) => ({
      id: c.id,
      fullname: c.fullname,
      shortname: c.shortname,
      category: c.coursecategory || '',
      progress: typeof c.progress === 'number' ? c.progress : null,
      image: c.courseimage || null,
      url: c.viewurl,
      startdate: c.startdate,
      enddate: c.enddate,
    }));
  }

  // Returns assignments across the given courses that are due in the future,
  // plus recently overdue ones that still haven't been submitted.
  async getUpcomingAssignments(courses, { overdueWindowDays = 14 } = {}) {
    if (!courses.length) return [];
    const now = Math.floor(Date.now() / 1000);
    const overdueFrom = now - overdueWindowDays * 86400;

    const data = await this.call('mod_assign_get_assignments', {
      courseids: courses.map((c) => c.id),
    });

    const candidates = [];
    for (const course of data.courses || []) {
      for (const a of course.assignments || []) {
        if (!a.duedate || a.duedate < overdueFrom) continue;
        candidates.push({
          id: a.id,
          cmid: a.cmid,
          name: a.name,
          courseId: course.id,
          courseName: course.fullname,
          courseShortname: course.shortname,
          duedate: a.duedate,
          cutoffdate: a.cutoffdate || 0,
          url: `${this.siteUrl}/mod/assign/view.php?id=${a.cmid}`,
        });
      }
    }

    // Submission status is one call per assignment; only done for the short
    // list of candidates, a few at a time.
    await mapLimit(candidates, 6, async (a) => {
      try {
        const s = await this.call('mod_assign_get_submission_status', { assignid: a.id });
        const sub = s.lastattempt?.submission || s.lastattempt?.teamsubmission;
        a.status = sub?.status || 'new'; // new | draft | submitted | reopened
        a.graded = s.lastattempt?.gradingstatus === 'graded';
      } catch {
        a.status = 'unknown';
      }
    });

    return candidates
      .filter((a) => a.duedate >= now || (a.status !== 'submitted' && !a.graded))
      .map((a) => ({ ...a, overdue: a.duedate < now }))
      .sort((x, y) => x.duedate - y.duedate);
  }
}

async function mapLimit(items, limit, fn) {
  let i = 0;
  const workers = Array.from({ length: Math.min(limit, items.length) }, async () => {
    while (i < items.length) await fn(items[i++]);
  });
  await Promise.all(workers);
}

module.exports = { MoodleClient, MoodleError, normalizeSiteUrl };
