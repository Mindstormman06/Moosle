/* global moosle */
const $ = (id) => document.getElementById(id);

const views = ['boot', 'login', 'dashboard'];
function show(view) {
  for (const v of views) $(`view-${v}`).hidden = v !== view;
}

// Moodle returns names with HTML entities (e.g. "&amp;"); decode to plain text.
function decode(str) {
  return new DOMParser().parseFromString(String(str ?? ''), 'text/html').documentElement.textContent;
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function courseColor(id) {
  const hue = (id * 137.508) % 360; // golden-angle spread
  return `hsl(${hue} 60% 55%)`;
}

// ---- Login ---------------------------------------------------------------

async function boot() {
  show('boot');
  const res = await moosle.restoreSession();
  if (res.ok && res.data.user) {
    enterDashboard(res.data.user);
    return;
  }
  const saved = res.ok ? res.data : {};
  $('login-site').value = saved.siteUrl || 'https://portal.itas.ca';
  $('login-username').value = saved.username || '';
  showLogin(res.ok ? null : res.error);
}

function showLogin(error) {
  $('login-password').value = '';
  $('login-error').hidden = !error;
  $('login-error').textContent = error || '';
  show('login');
  ($('login-username').value ? $('login-password') : $('login-username')).focus();
}

$('login-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const btn = $('login-submit');
  btn.disabled = true;
  btn.textContent = 'Signing in…';
  $('login-error').hidden = true;

  const res = await moosle.login({
    siteUrl: $('login-site').value,
    username: $('login-username').value.trim(),
    password: $('login-password').value,
    remember: $('login-remember').checked,
  });

  btn.disabled = false;
  btn.textContent = 'Sign in';
  if (res.ok) {
    $('login-password').value = '';
    enterDashboard(res.data.user);
  } else {
    showLogin(res.error);
  }
});

// ---- Dashboard -----------------------------------------------------------

function enterDashboard(user) {
  $('user-name').textContent = decode(user.fullname);
  $('site-name').textContent = decode(user.sitename);
  show('dashboard');
  refresh();
}

async function refresh() {
  const btn = $('btn-refresh');
  btn.disabled = true;
  btn.textContent = 'Loading…';
  $('dash-error').hidden = true;

  const res = await moosle.loadDashboard();

  btn.disabled = false;
  btn.textContent = 'Refresh';
  if (!res.ok) {
    if (res.code === 'invalidtoken') return showLogin(res.error);
    $('dash-error').textContent = res.error;
    $('dash-error').hidden = false;
    return;
  }
  const { courses, assignments, fetchedAt } = res.data;
  renderCourses(courses, assignments);
  renderAssignments(assignments);
  $('fetched-at').textContent = `Updated ${new Date(fetchedAt).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })}`;
}

function renderCourses(courses, assignments) {
  const list = $('courses');
  list.replaceChildren();
  $('course-count').textContent = courses.length;

  if (!courses.length) {
    list.append(el('li', 'empty', 'No current courses.'));
    return;
  }
  const pending = new Map();
  for (const a of assignments) {
    if (a.status !== 'submitted') pending.set(a.courseId, (pending.get(a.courseId) || 0) + 1);
  }

  for (const c of courses) {
    const li = el('li', 'course');
    const swatch = el('span', 'swatch');
    swatch.style.background = courseColor(c.id);
    const text = el('div');
    text.append(el('div', 'title', decode(c.fullname)), el('div', 'meta', decode(c.shortname)));
    li.append(swatch, text);
    const n = pending.get(c.id);
    if (n) li.append(el('span', 'n', `${n} due`));
    li.title = 'Open in browser';
    li.addEventListener('click', () => moosle.openExternal(c.url));
    list.append(li);
  }
}

function bucketFor(a, now) {
  if (a.overdue) return 'Overdue';
  const due = new Date(a.duedate * 1000);
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const days = Math.floor((due - startOfToday) / 86400000);
  if (days === 0) return 'Today';
  if (days === 1) return 'Tomorrow';
  if (days < 7) return 'This week';
  if (days < 14) return 'Next week';
  return 'Later';
}

function formatDue(ts) {
  const d = new Date(ts * 1000);
  return d.toLocaleString([], { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
}

function relative(ts) {
  const diff = ts * 1000 - Date.now();
  const abs = Math.abs(diff);
  const rtf = new Intl.RelativeTimeFormat([], { numeric: 'auto' });
  if (abs < 3600000) return rtf.format(Math.round(diff / 60000), 'minute');
  if (abs < 86400000 * 2) return rtf.format(Math.round(diff / 3600000), 'hour');
  return rtf.format(Math.round(diff / 86400000), 'day');
}

const STATUS = {
  submitted: ['submitted', 'Submitted'],
  draft: ['draft', 'Draft'],
  reopened: ['todo', 'Reopened'],
  new: ['todo', 'Not submitted'],
  unknown: ['todo', 'Status unknown'],
};

function renderAssignments(assignments) {
  const root = $('assignments');
  root.replaceChildren();
  $('assign-count').textContent = assignments.length;

  if (!assignments.length) {
    root.append(el('div', 'empty', 'Nothing due. Nice.'));
    return;
  }

  const now = new Date();
  let current = null;
  for (const a of assignments) {
    const bucket = bucketFor(a, now);
    if (bucket !== current) {
      current = bucket;
      root.append(el('div', `group-label${bucket === 'Overdue' ? ' overdue' : ''}`, bucket));
    }

    const row = el('div', 'assignment');
    const stripe = el('span', 'stripe');
    stripe.style.background = courseColor(a.courseId);

    const main = el('div');
    main.append(el('div', 'name', decode(a.name)), el('div', 'course-name', decode(a.courseName)));

    const when = el('div', 'when');
    when.append(el('div', 'due', formatDue(a.duedate)), el('div', 'muted', relative(a.duedate)));
    const [cls, label] = a.overdue && a.status !== 'submitted' ? ['overdue', 'Overdue'] : STATUS[a.status] || STATUS.unknown;
    when.append(el('span', `badge ${cls}`, label));

    row.append(stripe, main, when);
    row.title = 'Open in browser';
    row.addEventListener('click', () => moosle.openExternal(a.url));
    root.append(row);
  }
}

$('btn-refresh').addEventListener('click', refresh);
$('btn-logout').addEventListener('click', async () => {
  await moosle.logout();
  showLogin();
});

boot();
