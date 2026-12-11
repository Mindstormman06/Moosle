// Minimal fake Moodle for offline UI development. Accepts any username with
// password "test". Run:  npm run mock   then start the app with
//   $env:MOOSLE_SITE="http://localhost:8765"; npm run tauri dev
//
// The first part of the path picks how the site behaves, so one server acts
// as several sites: http://localhost:8765 signs in with a password,
// /providers also offers a single sign-on button, /sso signs in only in the
// browser (and, like most real sites, sends the link back on the official
// app's moodlemobile:// scheme), /basic offers no assignments, /noapp
// doesn't allow apps, and /down is down for maintenance. The browser sign-in
// signs in as "sso".
//
// GET /__maintenance?on=1 puts every site into maintenance, as if it started
// while the app was signed in, and ?on=0 ends it.
const crypto = require('node:crypto');
const http = require('node:http');

const { mockFiles } = require('./mock-files.cjs');

const PORT = Number(process.env.PORT || 8765);
// A token names its user, so several mock accounts can be signed in at once.
const TOKEN_PREFIX = 'mock-token-';
const PRIVATE_PREFIX = 'mock-private-';
const lastKey = {};
const now = Math.floor(Date.now() / 1000);
const day = 86400;

const courses = [
  { id: 11, fullname: 'ITAS 186 - Web Development &amp; Design', shortname: 'ITAS186' },
  { id: 12, fullname: 'ITAS 191 - Database Fundamentals', shortname: 'ITAS191' },
  { id: 13, fullname: 'ITAS 164 - Networking Basics', shortname: 'ITAS164' },
  { id: 14, fullname: 'ITAS 255 - Cloud Infrastructure', shortname: 'ITAS255' },
];

// Grades in each course's gradebook; course 13 hides its gradebook from students.
const gradebook = {
  11: [
    { itemname: 'Lab 5: Flexbox', itemtype: 'mod', itemmodule: 'assign', cmid: 509, graderaw: 18, gradedategraded: now - 2 * 3600, gradeformatted: '18.00', grademin: 0, grademax: 20 },
    { itemname: 'Quiz 3', itemtype: 'mod', itemmodule: 'quiz', cmid: 520, graderaw: 7.5, gradedategraded: now - 3 * day, gradeformatted: '7.50', grademin: 0, grademax: 10 },
    { itemname: 'Lab 6: CSS Grid layouts', itemtype: 'mod', itemmodule: 'assign', cmid: 501, graderaw: null, gradedategraded: null, gradeformatted: '-' },
    { itemname: null, itemtype: 'course', graderaw: 81.2, gradedategraded: now - 2 * 3600, grademin: 0, grademax: 100 },
  ],
  12: [
    { itemname: 'ER diagram', itemtype: 'mod', itemmodule: 'assign', cmid: 530, scaleid: 3, graderaw: 2, gradedategraded: now - 26 * 3600, gradeformatted: 'Pass', grademin: 1, grademax: 2 },
    { itemname: 'Participation', itemtype: 'manual', graderaw: 4, gradedategraded: now - 9 * day, gradeformatted: '4.00', grademin: 0, grademax: 5 },
  ],
  14: [],
};

// Each course's announcement forum, and its posts.
const announcements = {
  11: [
    { discussion: 41, subject: 'Lab 6 due date', message: '<p>Lab 6 is due <strong>tonight</strong>. Office hours run until 4 pm in room 210 if you are stuck on grid areas.</p>', userfullname: 'Pat Instructor', created: now - 5 * 3600, pinned: false },
    { discussion: 40, subject: 'Welcome to ITAS 186', message: '<p>Read the course outline before the first lab.</p>', userfullname: 'Pat Instructor', created: now - 30 * day, pinned: true },
  ],
  12: [
    { discussion: 52, subject: 'Midterm review moved to Friday', message: '<p>The review session moves to Friday at 10:00. Bring your questions about joins and normalization; we will work through the practice exam together.</p>', userfullname: 'Sam Teacher', created: now - 28 * 3600, pinned: false },
  ],
  13: [],
  14: [
    { discussion: 61, subject: 'AWS Academy accounts', message: '<p>Your AWS Academy invitations went out this morning.</p>', userfullname: 'Lee Cloud', created: now - 4 * day, pinned: false },
  ],
};

const assignments = [
  { id: 101, cmid: 501, course: 11, name: 'Lab 6: CSS Grid layouts', duedate: now + 5 * 3600, status: 'new' },
  { id: 102, cmid: 502, course: 11, name: 'Project 2 proposal', duedate: now + 3 * day, status: 'draft' },
  { id: 103, cmid: 503, course: 12, name: 'Assignment 4 - Normalization', duedate: now + 1 * day + 3600, status: 'new' },
  { id: 104, cmid: 504, course: 12, name: 'SQL Joins worksheet', duedate: now - 2 * day, status: 'new' },
  { id: 105, cmid: 505, course: 13, name: 'Subnetting practice', duedate: now + 9 * day, status: 'submitted' },
  { id: 106, cmid: 506, course: 14, name: 'Terraform lab', duedate: now + 20 * day, status: 'new' },
  { id: 107, cmid: 507, course: 13, name: 'Old lab (already submitted)', duedate: now - 4 * day, status: 'submitted' },
];

// What each assignment takes, as its settings would say. Lab 6 takes files and text and keeps drafts;
// the proposal is online text only and already has a draft; the rest take files and submit on save.
const takes = {
  101: { files: 3, bytes: 5 * 1024 * 1024, types: '.pdf,.docx,.zip,.txt', text: true, words: 200, drafts: 1, statement: '<p>This assignment is entirely my own work.</p>',
    intro: '<p>Build the <strong>grid layout</strong> from the lab handout.</p><ul><li>Submit your HTML and CSS as a .zip</li><li>Add a link to your live page</li></ul>' },
  102: { files: 0, text: true, words: 0, drafts: 1, intro: '<p>One page on what your project will do.</p>' },
};
const rulesOf = (a) => takes[a.id] ?? { files: 5, bytes: 0, types: '', text: false, drafts: 0, intro: '' };
// What each assignment holds: files go up into draft areas and are handed in from there.
const handedIn = {
  102: { files: [], text: '<p>We will build a <em>study planner</em>.</p><p>See <a href="https://example.com/plan">the plan</a>.</p>', format: 1, modified: now - day },
};
const draftAreas = {};
const holding = (a) => (handedIn[a.id] ??= { files: [], text: '', format: 1, modified: 0 });

// Other activities on the timeline. Moodle lists unsubmitted assignments there too.
const activities = [
  { id: 901, module: 'quiz', kind: 'Quiz', cmid: 601, course: 13, name: 'Quiz 3: Subnetting', due: now + 2 * day, action: 'Attempt quiz now' },
  { id: 902, module: 'forum', kind: 'Forum', cmid: 602, course: 11, name: 'Discussion: accessible forms', due: now + 4 * day, action: 'Add discussion topic' },
  { id: 903, module: 'lesson', kind: 'Lesson', cmid: 603, course: 14, name: 'Lesson: IAM basics', due: now + 6 * day + 3600, action: 'Start lesson' },
];

// What each course holds, as core_course_get_contents lists it. Files are
// served from /webservice/pluginfile.php to callers with a token.
const file = (root, item, name, mimetype, filepath = '/') => ({
  type: 'file', filename: name, filepath, filesize: mockFiles[name].length, mimetype, timemodified: now - 3 * day,
  fileurl: `${root}/webservice/pluginfile.php/77/mod_resource/content/${item}${filepath}${encodeURIComponent(name)}?forcedownload=1`,
});
const resource = (root, id, name, f) => ({ id, name, modname: 'resource', url: `${root}/mod/resource/view.php?id=${id}`, contents: [f] });
const activity = (root, id, name, modname) => ({ id, name, modname, url: `${root}/mod/${modname}/view.php?id=${id}` });
const link = (root, id, name, target) => ({ id, name, modname: 'url', url: `${root}/mod/url/view.php?id=${id}`, contents: [{ type: 'url', filename: name, fileurl: target }] });
// A long, Moodle-styled course summary, like the cards and folds real courses use.
const GENERAL_SUMMARY = `<div style="padding:16px; border:1px solid #444; border-radius:12px; color:#fff; background:#222">
<h1>WEB 120: Web Development &amp; Design</h1>
<p>Build and publish <em>responsive</em> sites.</p>
<div style="display:flex; flex-wrap:wrap; gap:12px; margin-bottom:12px">
<div style="flex:1 1 320px; border:1px solid var(--bs-border-color); border-radius:10px; padding:10px 14px"><strong>Instructor</strong><br>Pat Lee — <a href="mailto:pat@example.com">pat@example.com</a></div>
<div style="flex:1 1 320px; border:1px solid var(--bs-border-color); border-radius:10px; padding:10px 14px"><strong>Schedule</strong><br>Tuesdays • 9:00 AM – 2:00 PM</div>
<div style="flex:1 1 320px; border:1px solid var(--bs-border-color); border-radius:10px; padding:10px 14px"><strong>Platform</strong><br>GitHub Classroom</div>
</div>
<div style="display:flex; flex-wrap:wrap; gap:12px; margin-bottom:12px">
<a href="https://github.com/" style="flex:1 1 220px; display:block; text-decoration:none; border:1px solid #555; border-radius:10px; padding:10px 14px; position:fixed; top:0"> <strong>GitHub</strong><br>Open your repos </a>
<a href="/mod/forum/view.php?id=101" style="flex:1 1 220px; display:block; text-decoration:none; border:1px solid #555; border-radius:10px; padding:10px 14px"> <strong>Announcements</strong><br>Stay up to date </a>
<a href="/mod/resource/view.php?id=301" style="flex:1 1 220px; display:block; text-decoration:none; border:1px solid #555; border-radius:10px; padding:10px 14px"> <strong>Syllabus</strong><br>Outline &amp; policies </a>
<a href="https://help.example.com/" style="flex:1 1 220px; display:block; text-decoration:none; border:1px solid #555; border-radius:10px; padding:10px 14px"> <strong>Help Desk</strong><br>Create a ticket </a>
</div>
<div class="row">
<div class="col-md-6"><div class="card h-100"><div class="card-body"><h3>What you'll learn</h3><ul><li>Semantic HTML and accessible forms.</li><li>CSS layout: flexbox and grid.</li><li>Responsive design for phones and tablets.</li></ul></div></div></div>
<div class="col-md-6"><div class="card h-100"><div class="card-body"><h3>Resources</h3><ul><li><a href="https://developer.mozilla.org/">MDN</a> — reference.</li><li>VS Code for editing.</li></ul></div></div></div>
</div>
<details style="margin-top:12px"><summary><strong>About the course</strong> (click to expand)</summary><p>This course covers the core skills to design, build and publish a website.</p></details>
<img src="https://example.com/banner.png" alt="Banner"><script>alert(1)</script></div>`;

function courseContents(root, courseId) {
  if (courseId !== 11) {
    return [{ id: courseId * 10, name: 'General', summary: '', section: 0, modules: [activity(root, courseId * 100, 'Announcements', 'forum')] }];
  }
  return [
    { id: 110, name: 'General', summary: GENERAL_SUMMARY, section: 0, modules: [
      { id: 700, name: 'Read the outline before week 1', modname: 'label', url: `${root}/mod/label/view.php?id=700`, noviewlink: true, description: '<p>Read the outline before <em>week 1</em>.</p>' },
      resource(root, 701, 'Course outline', file(root, 1, 'ITAS186 outline.pdf', 'application/pdf')),
      activity(root, 702, 'Announcements', 'forum'),
    ] },
    { id: 111, name: 'Week 1 - Layout', summary: '<p>Readings: <em>Flexbox</em> and <em>Grid</em> chapters.</p><ul><li>Lecture slides</li><li>Lab 1</li></ul>', section: 1, modules: [
      resource(root, 703, 'Lab handout', file(root, 2, 'Lab 6 handout.docx', 'application/vnd.openxmlformats-officedocument.wordprocessingml.document')),
      link(root, 704, 'CSS Grid in 10 minutes', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ'),
      link(root, 705, 'MDN: CSS Grid', 'https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_grid_layout'),
      { ...activity(root, 501, 'Lab 6: CSS Grid layouts', 'assign') },
      { ...activity(root, 706, 'Hidden quiz', 'quiz'), uservisible: false },
    ] },
    { id: 112, name: 'Week 2 - Projects', summary: '', section: 2, modules: [
      { id: 707, name: 'Starter files', modname: 'folder', url: `${root}/mod/folder/view.php?id=707`, contents: [
        file(root, 3, 'index.html', 'text/html'), file(root, 3, 'style.css', 'text/css'), file(root, 3, 'logo.png', 'image/png', '/images/'),
      ] },
      resource(root, 708, 'Grading rubric', file(root, 4, 'Rubric.xlsx', 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet')),
      resource(root, 709, 'Week 2 slides', file(root, 5, 'Week 2 slides.odp', 'application/vnd.oasis.opendocument.presentation')),
    ] },
    { id: 113, name: 'Week 3', summary: '', section: 3, modules: [], uservisible: false },
  ];
}

// The users' own calendar events, by username, as Moodle keeps them.
const userEvents = {};
let nextEventId = 7000;
const ownEvents = (p) => (userEvents[p.get('wstoken').slice(TOKEN_PREFIX.length)] ??= []);

// Notifications and unread messages, newest last. /__notify adds one, as the site would.
const feed = [{ id: 1, subject: 'Welcome to Mock Moodle', smallmessage: 'Your account is ready.', component: 'moodle', eventtype: 'newlogin', contexturl: '' }];
const inbox = [];

// Completion tracking: the quiz is marked complete by hand; nothing else is tracked.
const completion = { 601: { tracking: 1, state: 0 } };

function timelineEvents(from) {
  const courseOf = (id) => { const c = courses.find((x) => x.id === id); return { id: c.id, fullname: c.fullname, shortname: c.shortname }; };
  const fromAssignments = assignments.filter((a) => a.status !== 'submitted').map((a) => ({
    id: 800 + a.id, name: `${a.name} is due`, activityname: a.name, activitystr: 'Assignment is due', modulename: 'assign', instance: a.cmid,
    timesort: a.duedate, course: courseOf(a.course), action: { name: 'Add submission', actionable: true }, url: `http://localhost:${PORT}/mod/assign/view.php?id=${a.cmid}`,
  }));
  // Like Moodle, the timeline leaves out activities already complete.
  const others = activities.filter((a) => !completion[a.cmid]?.state).map((a) => ({
    id: a.id, name: `${a.name} closes`, activityname: a.name, activitystr: a.kind, modulename: a.module, instance: a.id,
    timesort: a.due, course: courseOf(a.course), action: { name: a.action, actionable: true }, url: `http://localhost:${PORT}/mod/${a.module}/view.php?id=${a.cmid}`,
  }));
  return [...fromAssignments, ...others].filter((e) => e.timesort >= from).sort((x, y) => x.timesort - y.timesort || x.id - y.id);
}

const functions = {
  core_webservice_get_site_info: (p, mode) => ({
    sitename: 'Mock Moodle', username: p.get('wstoken').slice(TOKEN_PREFIX.length), fullname: 'Test Student', userid: 2,
    userpictureurl: '', release: '4.5 (mock)',
    // What the mock answers, plus two it doesn't, so the settings page shows both kinds.
    functions: [...Object.keys(functions), 'tool_mobile_get_autologin_key']
      .filter((name) => mode !== 'basic' || !name.startsWith('mod_assign_'))
      .map((name) => ({ name, version: '2024100700' })),
    advancedfeatures: [{ name: 'enablecompletion', value: 1 }],
  }),
  core_course_get_enrolled_courses_by_timeline_classification: () => ({
    courses: courses.map((c) => ({ ...c, coursecategory: 'ITAS', progress: 40, viewurl: `http://localhost:${PORT}/course/view.php?id=${c.id}` })),
    nextoffset: 0,
  }),
  core_course_get_contents: (p, mode, root) => courseContents(root, Number(p.get('courseid'))),
  gradereport_user_get_grade_items: (p) => {
    const course = Number(p.get('courseid'));
    if (!(course in gradebook)) return { exception: 'required_capability_exception', errorcode: 'nopermissions', message: 'Sorry, but you do not currently have permissions to do that (View grades).' };
    return { usergrades: [{ courseid: course, userid: 2, gradeitems: gradebook[course] }], warnings: [] };
  },
  mod_forum_get_forums_by_courses: (p) => [...p.entries()]
    .filter(([k]) => k.startsWith('courseids['))
    .map(([, v]) => Number(v))
    .flatMap((course) => [
      { id: 900 + course, course, type: 'news', name: 'Announcements', cmid: 800 + course },
      { id: 950 + course, course, type: 'general', name: 'Course Q&A', cmid: 850 + course },
    ]),
  mod_forum_get_forum_discussions: (p) => {
    const course = Number(p.get('forumid')) - 900;
    const posts = announcements[course] ?? [];
    return { discussions: posts.slice(0, Number(p.get('perpage')) || posts.length), warnings: [] };
  },
  mod_assign_get_assignments: (p) => ({
    courses: courses.filter((c) => !p.get('courseids[0]') || String(c.id) === p.get('courseids[0]')).map((c) => ({
      id: c.id, fullname: c.fullname, shortname: c.shortname,
      assignments: assignments.filter((a) => a.course === c.id).map((a) => {
        const r = rulesOf(a);
        const config = (plugin, name, value) => ({ plugin, subtype: 'assignsubmission', name, value: String(value) });
        return {
          id: a.id, cmid: a.cmid, name: a.name, duedate: a.duedate, cutoffdate: 0, intro: r.intro, introformat: 1,
          submissiondrafts: r.drafts, requiresubmissionstatement: r.statement ? 1 : 0, submissionstatement: r.statement ?? '',
          configs: [
            config('file', 'enabled', r.files ? 1 : 0), config('file', 'maxfilesubmissions', r.files), config('file', 'maxsubmissionsizebytes', r.bytes ?? 0),
            config('file', 'filetypeslist', r.types ?? ''), config('onlinetext', 'enabled', r.text ? 1 : 0),
            config('onlinetext', 'wordlimit', r.words ?? 0), config('onlinetext', 'wordlimitenabled', r.words ? 1 : 0),
          ],
        };
      }),
    })),
    warnings: [],
  }),
  // Pages through the timeline as Moodle does: by limitnum, after the last event id seen.
  core_calendar_get_action_events_by_timesort: (p) => {
    const events = timelineEvents(Number(p.get('timesortfrom') || 0));
    const after = Number(p.get('aftereventid') || 0);
    const start = after ? events.findIndex((e) => e.id === after) + 1 : 0;
    const page = events.slice(start, start + Number(p.get('limitnum') || 20));
    return { events: page, firstid: page[0]?.id ?? 0, lastid: page.at(-1)?.id ?? 0 };
  },
  core_calendar_get_calendar_export_token: (p) => ({ token: `export-${p.get('wstoken').slice(TOKEN_PREFIX.length)}`, warnings: [] }),
  core_calendar_get_calendar_events: (p) => ({
    events: ownEvents(p).filter((e) => e.timestart >= Number(p.get('options[timestart]') || 0)),
    warnings: [],
  }),
  core_calendar_create_calendar_events: (p) => {
    const event = { id: nextEventId++, name: p.get('events[0][name]'), eventtype: 'user', timestart: Number(p.get('events[0][timestart]')), timeduration: 0, courseid: 0 };
    ownEvents(p).push(event);
    return { events: [event], warnings: [] };
  },
  core_calendar_delete_calendar_events: (p) => {
    const events = ownEvents(p);
    const at = events.findIndex((e) => e.id === Number(p.get('events[0][eventid]')));
    if (at < 0) return { exception: 'dml_missing_record_exception', errorcode: 'invalidrecord', message: 'Cannot find data record in database table event.' };
    events.splice(at, 1);
    return null;
  },
  message_popup_get_popup_notifications: () => ({
    notifications: [...feed].reverse().slice(0, 20).map((n) => ({ ...n, useridto: 2, timecreated: Math.floor(Date.now() / 1000), read: false })),
    unreadcount: feed.length,
  }),
  core_message_get_messages: () => ({
    messages: [...inbox].reverse().map((m) => ({ ...m, useridto: 2, timecreated: Math.floor(Date.now() / 1000) })),
    warnings: [],
  }),
  core_completion_get_activities_completion_status: (p) => ({
    statuses: activities.filter((a) => a.course === Number(p.get('courseid')))
      .map((a) => ({ cmid: a.cmid, modname: a.module, instance: a.id, state: completion[a.cmid]?.state ?? 0, timecompleted: 0, tracking: completion[a.cmid]?.tracking ?? 0 })),
    warnings: [],
  }),
  core_completion_update_activity_completion_status_manually: (p) => {
    const c = completion[Number(p.get('cmid'))];
    if (!c || c.tracking !== 1) return { exception: 'moodle_exception', errorcode: 'cannotmanualctrack', message: 'Activity does not have manual tracking' };
    c.state = p.get('completed') === '1' ? 1 : 0;
    return { status: true, warnings: [] };
  },
  mod_assign_get_submission_status: (p, mode, root) => {
    const a = assignments.find((x) => String(x.id) === p.get('assignid'));
    if (!a) return { exception: 'dml_missing_record_exception', errorcode: 'invalidrecord', message: 'Can not find data record in database.' };
    const r = rulesOf(a);
    const held = holding(a);
    const plugins = [];
    if (r.files) {
      plugins.push({ type: 'file', name: 'File submissions', fileareas: [{ area: 'submission_files', files: held.files.map((f) => ({
        filename: f.name, filepath: '/', filesize: f.data.length, mimetype: 'application/octet-stream', timemodified: held.modified,
        fileurl: `${root}/webservice/pluginfile.php/77/assignsubmission_file/submission_files/${a.id}/${encodeURIComponent(f.name)}`,
      })) }] });
    }
    if (r.text) plugins.push({ type: 'onlinetext', name: 'Online text', editorfields: [{ name: 'onlinetext', description: 'Online text', text: held.text, format: held.format }] });
    const submitted = a.status === 'submitted';
    return {
      lastattempt: {
        submission: { id: a.id, status: a.status || 'new', timemodified: held.modified, plugins },
        submissionsenabled: true, locked: false, graded: false,
        canedit: !(submitted && r.drafts), cansubmit: r.drafts === 1 && a.status === 'draft', gradingstatus: 'notgraded',
      },
      warnings: [],
    };
  },
  mod_assign_save_submission: (p) => {
    const a = assignments.find((x) => String(x.id) === p.get('assignmentid'));
    const r = rulesOf(a);
    if (a.status === 'submitted' && r.drafts) return [{ item: a.name, itemid: a.id, warningcode: 'couldnotsavesubmission', message: 'This submission has already been submitted for grading.' }];
    const held = holding(a);
    const area = p.get('plugindata[files_filemanager]');
    if (area !== null) held.files = draftAreas[area] ?? [];
    if (p.get('plugindata[onlinetext_editor][text]') !== null) {
      held.text = p.get('plugindata[onlinetext_editor][text]');
      held.format = Number(p.get('plugindata[onlinetext_editor][format]'));
    }
    held.modified = Math.floor(Date.now() / 1000);
    a.status = r.drafts ? 'draft' : 'submitted';
    return [];
  },
  mod_assign_submit_for_grading: (p) => {
    const a = assignments.find((x) => String(x.id) === p.get('assignmentid'));
    if (rulesOf(a).statement && p.get('acceptsubmissionstatement') !== '1') {
      return [{ item: a.name, itemid: a.id, warningcode: 'couldnotsubmitforgrading', message: 'You are required to agree to the submission statement.' }];
    }
    a.status = 'submitted';
    return [];
  },
};

let maintenance = false;
const MODES = ['providers', 'sso', 'basic', 'noapp', 'down'];

function publicConfig(root, mode) {
  return {
    wwwroot: root, httpswwwroot: root, sitename: mode ? `Mock Moodle (${mode})` : 'Mock Moodle',
    enablewebservices: 1, enablemobilewebservice: mode === 'noapp' ? 0 : 1,
    maintenanceenabled: mode === 'down' || maintenance ? 1 : 0,
    maintenancemessage: '<p>Back <b>soon</b> &amp; better.</p>',
    logourl: '', compactlogourl: `${root}/logo.svg`,
    typeoflogin: mode === 'sso' ? 2 : 1, forgottenpasswordurl: '', launchurl: `${root}/admin/tool/mobile/launch.php`,
    identityproviders: mode === 'providers' ? [{ name: 'Mock Identity', iconurl: '', url: `${root}/auth/oauth2/login.php?id=7&wantsurl=%2F` }] : [],
  };
}

// The parts of a multipart/form-data body: each with its field name, file name if it is a file, and bytes.
function multipart(raw, contentType) {
  const boundary = contentType.match(/boundary=(?:"([^"]+)"|([^;]+))/);
  if (!boundary) return [];
  const marker = Buffer.from(`--${boundary[1] || boundary[2]}`);
  const parts = [];
  let at = raw.indexOf(marker);
  while (at >= 0) {
    const next = raw.indexOf(marker, at + marker.length);
    if (next < 0) break;
    const part = raw.subarray(at + marker.length + 2, next - 2);
    const split = part.indexOf('\r\n\r\n');
    const head = part.subarray(0, split).toString();
    parts.push({ name: head.match(/name="([^"]*)"/)?.[1], filename: head.match(/filename="([^"]*)"/)?.[1], data: part.subarray(split + 4) });
    at = next;
  }
  return parts;
}

http.createServer((req, res) => {
  const chunks = [];
  req.on('data', (c) => chunks.push(c));
  req.on('end', () => {
    const raw = Buffer.concat(chunks);
    const body = raw.toString();
    const p = new URLSearchParams(body);
    const send = (obj) => { res.setHeader('Content-Type', 'application/json'); res.end(JSON.stringify(obj)); };
    const [first, ...rest] = req.url.split('?')[0].split('/').filter(Boolean);
    const mode = MODES.includes(first) ? first : null;
    const url = '/' + (mode ? rest : [first, ...rest]).filter(Boolean).join('/');
    const root = `http://${req.headers.host}${mode ? '/' + mode : ''}`;

    if (url === '/lib/ajax/service-nologin.php') {
      const [call] = JSON.parse(body || '[]');
      if (call?.methodname !== 'tool_mobile_get_public_config') {
        return send([{ error: true, exception: { message: `Unknown function ${call?.methodname}`, errorcode: 'invalidrecord' } }]);
      }
      return send([{ error: false, data: publicConfig(root, mode) }]);
    }

    // Adds a notification or message: /__notify?kind=grade|post|site|message
    if (url === '/__notify') {
      const kind = new URLSearchParams(req.url.split('?')[1] || '').get('kind');
      const id = feed.length + inbox.length + 100;
      if (kind === 'message') inbox.push({ id, userfromfullname: 'Sam Instructor', smallmessage: 'Can you resend your lab?', text: '<p>Can you resend your lab?</p>' });
      else feed.push({
        grade: { id, subject: 'Lab 6 was graded', smallmessage: 'Your grade: 18/20', component: 'mod_assign', eventtype: 'assign_notification', contexturl: `${root}/mod/assign/view.php?id=501` },
        post: { id, subject: 'New post in Course Q&amp;A', smallmessage: 'Midterm review moved to Friday', component: 'mod_forum', eventtype: 'posts', contexturl: `${root}/mod/forum/discuss.php?d=4` },
        site: { id, subject: 'You earned a badge', smallmessage: '', component: 'moodle', eventtype: 'badgerecipientnotice', contexturl: '' },
      }[kind]);
      return send({ ok: true });
    }
    // Moves an assignment's due date, as an instructor would: /__move?id=103&hours=24
    if (url === '/__move') {
      const q = new URLSearchParams(req.url.split('?')[1] || '');
      const assignment = assignments.find((a) => a.id === Number(q.get('id')));
      if (assignment) assignment.duedate += Number(q.get('hours') || 0) * 3600;
      return send({ moved: assignment ?? null });
    }
    if (url === '/__maintenance') {
      maintenance = new URLSearchParams(req.url.split('?')[1] || '').get('on') === '1';
      return send({ maintenance });
    }
    const down = mode === 'down' || maintenance;
    if (down && (url === '/webservice/rest/server.php' || url === '/login/token.php')) {
      return send({ exception: 'moodle_exception', errorcode: 'sitemaintenance', message: 'The site is undergoing maintenance and is currently not available' });
    }
    if (url === '/logo.svg') {
      res.setHeader('Content-Type', 'image/svg+xml');
      return res.end('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="12" fill="#d9534f"/><text x="32" y="42" font-family="sans-serif" font-size="26" font-weight="700" fill="#fff" text-anchor="middle">MM</text></svg>');
    }
    if (url === '/admin/tool/mobile/launch.php') {
      const q = new URLSearchParams(req.url.split('?')[1] || '');
      const siteId = crypto.createHash('md5').update(root + q.get('passport')).digest('hex');
      const scheme = mode === 'sso' ? 'moodlemobile' : q.get('urlscheme');
      res.statusCode = 303;
      res.setHeader('Location', `${scheme}://token=${Buffer.from(`${siteId}:::${TOKEN_PREFIX}sso:::${PRIVATE_PREFIX}sso`).toString('base64')}`);
      return res.end();
    }
    if (url === '/admin/tool/mobile/autologin.php') {
      const q = new URLSearchParams(req.url.split('?')[1] || '');
      res.statusCode = 303;
      res.setHeader('Location', q.get('urltogo') || '/');
      return res.end();
    }
    if (url === '/login/token.php') {
      return p.get('password') === 'test'
        ? send({ token: TOKEN_PREFIX + p.get('username'), privatetoken: PRIVATE_PREFIX + p.get('username') })
        : send({ error: 'Invalid login, please try again', errorcode: 'invalidlogin' });
    }
    // Files going up into a draft area, as the Moodle app sends them.
    if (url === '/webservice/upload.php') {
      const parts = multipart(raw, req.headers['content-type'] || '');
      const field = (name) => parts.find((x) => x.name === name && x.filename === undefined)?.data.toString();
      if (!field('token')?.startsWith(TOKEN_PREFIX)) return send({ error: 'Invalid token - token not found', errorcode: 'invalidtoken' });
      const itemid = Number(field('itemid')) || Math.floor(Math.random() * 999999999) + 1;
      const files = parts.filter((x) => x.filename !== undefined);
      (draftAreas[itemid] ??= []).push(...files.map((f) => ({ name: f.filename, data: f.data })));
      return send(files.map((f) => ({ component: 'user', contextid: 5, userid: 2, filearea: 'draft', filename: f.filename, filepath: '/', itemid, license: 'unknown', author: 'Test Student', source: '' })));
    }
    // Course files, as Moodle serves them to apps: only with a valid token.
    if (url.startsWith('/webservice/pluginfile.php/')) {
      const token = new URLSearchParams(req.url.split('?')[1] || '').get('token');
      if (!token?.startsWith(TOKEN_PREFIX)) {
        res.setHeader('Content-Type', 'application/json');
        return res.end(JSON.stringify({ error: 'Invalid token - token not found', errorcode: 'invalidtoken' }));
      }
      const name = decodeURIComponent(url.split('/').pop());
      const submission = url.match(/assignsubmission_file\/submission_files\/(\d+)\//);
      const data = submission ? handedIn[submission[1]]?.files.find((f) => f.name === name)?.data : mockFiles[name];
      if (!data) { res.statusCode = 404; return res.end('Not found'); }
      return res.end(data);
    }
    if (url === '/webservice/rest/server.php') {
      if (!p.get('wstoken')?.startsWith(TOKEN_PREFIX)) return send({ exception: 'moodle_exception', errorcode: 'invalidtoken', message: 'Invalid token - token not found' });
      // As Moodle does: only for the apps, with the private token, at most one key every 6 minutes.
      if (p.get('wsfunction') === 'tool_mobile_get_autologin_key') {
        const user = p.get('wstoken').slice(TOKEN_PREFIX.length);
        const fail = (errorcode, message) => send({ exception: 'moodle_exception', errorcode, message });
        if (!String(req.headers['user-agent']).includes('MoodleMobile')) return fail('apprequired', 'This functionality is only available from the Moodle app.');
        if (p.get('privatetoken') !== PRIVATE_PREFIX + user) return fail('invalidprivatetoken', 'Invalid private token.');
        if (Date.now() - (lastKey[user] ?? 0) < 6 * 60 * 1000) return fail('autologinkeygenerationlockout', 'Too many requests. Wait before asking again.');
        lastKey[user] = Date.now();
        return send({ key: `key-${user}-${lastKey[user]}`, autologinurl: `${root}/admin/tool/mobile/autologin.php`, warnings: [] });
      }
      const fn = functions[p.get('wsfunction')];
      if (!fn) return send({ exception: 'moodle_exception', errorcode: 'invalidrecord', message: `Unknown function ${p.get('wsfunction')}` });
      return send(fn(p, mode, root));
    }
    res.statusCode = 404;
    res.end('Not found');
  });
}).listen(PORT, () => console.log(`Mock Moodle on http://localhost:${PORT} (any username, password "test")`));
