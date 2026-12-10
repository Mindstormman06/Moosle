// Quick end-to-end check of the Moodle API without the UI.
//   npm run check                         (prompts for site/username/password)
//   MOOSLE_SITE=http://localhost:8765 npm run check
const readline = require('node:readline');
const { MoodleClient } = require('../src/main/moodle-client');

function ask(question, { hidden = false } = {}) {
  return new Promise((resolve) => {
    const rl = readline.createInterface({ input: process.stdin, output: process.stdout, terminal: true });
    if (hidden) {
      rl._writeToOutput = (s) => { if (s.startsWith(question)) rl.output.write(s); };
    }
    rl.question(question, (answer) => {
      rl.close();
      if (hidden) process.stdout.write('\n');
      resolve(answer);
    });
  });
}

(async () => {
  const site = process.env.MOOSLE_SITE || (await ask('Site [https://portal.itas.ca]: ')) || 'https://portal.itas.ca';
  const username = await ask('Username: ');
  const password = await ask('Password: ', { hidden: true });

  const client = new MoodleClient(site);
  await client.login(username, password);
  const info = await client.getSiteInfo();
  console.log(`\nLogged in as ${info.fullname} on ${info.sitename} (Moodle ${info.release})`);

  const courses = await client.getCourses();
  console.log(`\nCourses (${courses.length}):`);
  for (const c of courses) console.log(`  [${c.id}] ${c.fullname}`);

  const assignments = await client.getUpcomingAssignments(courses);
  console.log(`\nUpcoming assignments (${assignments.length}):`);
  for (const a of assignments) {
    const due = new Date(a.duedate * 1000).toLocaleString();
    console.log(`  ${due.padEnd(24)} ${a.status.padEnd(10)} ${a.courseShortname} - ${a.name}${a.overdue ? '  (OVERDUE)' : ''}`);
  }
})().catch((err) => {
  console.error(`\nError: ${err.message}${err.code ? ` [${err.code}]` : ''}`);
  process.exit(1);
});
