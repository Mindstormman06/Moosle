// Minimal fake Moodle for offline UI development. Accepts any username with
// password "test". Run:  npm run mock   then start the app with
//   $env:MOOSLE_SITE="http://localhost:8765"; npm run tauri dev
//
// The first part of the path picks how the site behaves, so one server acts
// as several sites: http://localhost:8765 signs in with a password,
// /noapp doesn't allow apps, and /down is down for maintenance.
const http = require('node:http');

const PORT = Number(process.env.PORT || 8765);
const TOKEN = 'mock-token-123';
const now = Math.floor(Date.now() / 1000);
const day = 86400;

const courses = [
  { id: 11, fullname: 'ITAS 186 - Web Development &amp; Design', shortname: 'ITAS186' },
  { id: 12, fullname: 'ITAS 191 - Database Fundamentals', shortname: 'ITAS191' },
  { id: 13, fullname: 'ITAS 164 - Networking Basics', shortname: 'ITAS164' },
  { id: 14, fullname: 'ITAS 255 - Cloud Infrastructure', shortname: 'ITAS255' },
];

const assignments = [
  { id: 101, cmid: 501, course: 11, name: 'Lab 6: CSS Grid layouts', duedate: now + 5 * 3600, status: 'new' },
  { id: 102, cmid: 502, course: 11, name: 'Project 2 proposal', duedate: now + 3 * day, status: 'draft' },
  { id: 103, cmid: 503, course: 12, name: 'Assignment 4 - Normalization', duedate: now + 1 * day + 3600, status: 'new' },
  { id: 104, cmid: 504, course: 12, name: 'SQL Joins worksheet', duedate: now - 2 * day, status: 'new' },
  { id: 105, cmid: 505, course: 13, name: 'Subnetting practice', duedate: now + 9 * day, status: 'submitted' },
  { id: 106, cmid: 506, course: 14, name: 'Terraform lab', duedate: now + 20 * day, status: 'new' },
  { id: 107, cmid: 507, course: 13, name: 'Old lab (already submitted)', duedate: now - 4 * day, status: 'submitted' },
];

const functions = {
  core_webservice_get_site_info: () => ({
    sitename: 'Mock Moodle', username: 'student', fullname: 'Test Student', userid: 2,
    userpictureurl: '', release: '4.5 (mock)',
  }),
  core_course_get_enrolled_courses_by_timeline_classification: () => ({
    courses: courses.map((c) => ({ ...c, coursecategory: 'ITAS', progress: 40, viewurl: `http://localhost:${PORT}/course/view.php?id=${c.id}` })),
    nextoffset: 0,
  }),
  mod_assign_get_assignments: () => ({
    courses: courses.map((c) => ({
      id: c.id, fullname: c.fullname, shortname: c.shortname,
      assignments: assignments.filter((a) => a.course === c.id).map((a) => ({ id: a.id, cmid: a.cmid, name: a.name, duedate: a.duedate, cutoffdate: 0 })),
    })),
    warnings: [],
  }),
  mod_assign_get_submission_status: (p) => {
    const a = assignments.find((x) => String(x.id) === p.get('assignid'));
    return { lastattempt: { submission: { status: a?.status || 'new' }, gradingstatus: 'notgraded' } };
  },
};

const MODES = ['noapp', 'down'];

function publicConfig(root, mode) {
  return {
    wwwroot: root, httpswwwroot: root, sitename: mode ? `Mock Moodle (${mode})` : 'Mock Moodle',
    enablewebservices: 1, enablemobilewebservice: mode === 'noapp' ? 0 : 1,
    maintenanceenabled: mode === 'down' ? 1 : 0,
    maintenancemessage: '<p>Back <b>soon</b> &amp; better.</p>',
    typeoflogin: 1, forgottenpasswordurl: '', identityproviders: [],
  };
}

http.createServer((req, res) => {
  let body = '';
  req.on('data', (c) => (body += c));
  req.on('end', () => {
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

    if (url === '/login/token.php') {
      return p.get('password') === 'test'
        ? send({ token: TOKEN, privatetoken: null })
        : send({ error: 'Invalid login, please try again', errorcode: 'invalidlogin' });
    }
    if (url === '/webservice/rest/server.php') {
      if (p.get('wstoken') !== TOKEN) return send({ exception: 'moodle_exception', errorcode: 'invalidtoken', message: 'Invalid token - token not found' });
      const fn = functions[p.get('wsfunction')];
      if (!fn) return send({ exception: 'moodle_exception', errorcode: 'invalidrecord', message: `Unknown function ${p.get('wsfunction')}` });
      return send(fn(p));
    }
    res.statusCode = 404;
    res.end('Not found');
  });
}).listen(PORT, () => console.log(`Mock Moodle on http://localhost:${PORT} (any username, password "test")`));
