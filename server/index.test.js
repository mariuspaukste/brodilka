import test from 'node:test';
import assert from 'node:assert/strict';
import server, { question, folkQuestion, fateQuestion, wake } from './src/index.js';

const HOME = 'https://mariuspaukste.github.io';
const town = (id, more = {}) => ({ id, name: 'Thornmere', purse: 120, people: 98, bread: 6.5, makes: ['iron & tools'], dear: [], cheap: ['wool'], troubles: ['Wolves on the road'], last: 'wait', may: ['wait', 'guards', 'feast'], ...more });
const post = (body, from = HOME) => new Request('https://x.dev/', { method: 'POST', headers: { Origin: from }, body: typeof body === 'string' ? body : JSON.stringify(body) });
const env = (run) => ({ ORIGINS: HOME, MODEL: 'clef-flash', AI: { run } });

test('asks one question for each town, and gives back how likely each move is', async () => {
  let asked;
  const r = await server.fetch(post({ day: 11, towns: [town(5), town(9, { may: ['wait', 'tolls'] })] }), env(async (m, q) => {
    asked = [m, q];
    return { answers: {
      t5: { type: 'choice', choice: 'guards', confidence: 0.9, probabilities: { wait: 0.08, guards: 0.9, feast: 0.02 } },
      t9: { type: 'choice', choice: 'tolls', probabilities: { wait: 0.4, tolls: 0.6, feast: 3 } },
    } };
  }));
  assert.equal(r.status, 200);
  assert.equal(r.headers.get('Access-Control-Allow-Origin'), HOME);
  assert.deepEqual(await r.json(), { ok: true, day: 11, towns: { 5: { wait: 0.08, guards: 0.9, feast: 0.02 }, 9: { wait: 0.4, tolls: 0.6 } } });
  assert.equal(asked[0], '@cf/cloudflare/clef-flash');
  assert.deepEqual(Object.keys(asked[1].questions), ['t5', 't9']);
  assert.deepEqual(Object.keys(asked[1].questions.t9.criteria), ['wait', 'tolls']);
});

test('a town may have a neighbour before it, and is ruled by somebody', async () => {
  const neighbour = { name: 'Karak <b>', feeling: -60, rules: 'shields', fever: true, bread: 3, strength: 80, war: [12, -40], may: ['nothing', 'embargo', 'relief', 'gold'] };
  let asked;
  const r = await server.fetch(post({ day: 11, towns: [town(5, { rules: 'healers', reign: 12, neighbour }), town(9, { rules: 'kings', neighbour: { may: ['nothing'] } })] }), env(async (m, q) => {
    asked = q;
    return { answers: { t5: { choice: 'guards' }, e5: { probabilities: { nothing: 0.3, relief: 0.7, gold: 1 } } } };
  }));
  assert.deepEqual(await r.json(), { ok: true, day: 11, towns: { 5: { guards: 1 } }, envoys: { 5: { nothing: 0.3, relief: 0.7 } } });
  assert.deepEqual(Object.keys(asked.questions), ['t5', 'e5', 't9']);
  assert.deepEqual(Object.keys(asked.questions.e5.criteria), ['nothing', 'embargo', 'relief']);
  assert.match(asked.state.t5.ruled_by, /Healers/);
  assert.equal(asked.state.t5.neighbour.terms, 'bitter enemies');
  assert.deepEqual(asked.state.t5.neighbour.at_war_with_us, { days: 12, we_are: 'losing' });
  assert.ok(!/</.test(asked.state.t5.neighbour.name) && !asked.state.t9.ruled_by);
});

test('used up: says until when, and asks no more', async () => {
  let n = 0;
  const e = env(async () => { n += 1; throw new Error('4006: you have used up your daily free allocation of 10,000 neurons'); });
  for (let k = 0; k < 3; k++) {
    const r = await server.fetch(post({ day: 1, towns: [town(5)] }), e);
    assert.equal(r.status, 503);
    const b = await r.json();
    assert.equal(b.why, 'used up');
    assert.ok(b.until > Date.now() && b.until <= Date.now() + 864e5 && b.until % 864e5 === 0);
  }
  assert.equal(n, 1);
  wake();
});

test('any other fault is a fault, and passes', async () => {
  const r = await server.fetch(post({ day: 1, towns: [town(5)] }), env(async () => { throw new Error('upstream'); }));
  assert.equal(r.status, 502);
  const again = await server.fetch(post({ day: 1, towns: [town(5)] }), env(async () => ({ answers: {} })));
  assert.deepEqual((await again.json()).towns, {});
});

test('strangers, nonsense and floods are turned away before the model', async () => {
  const never = env(async () => assert.fail('asked'));
  assert.equal((await server.fetch(post({ towns: [town(5)] }, 'https://evil.example'), never)).status, 403);
  assert.equal((await server.fetch(post('{'), never)).status, 400);
  assert.equal((await server.fetch(post('null'), never)).status, 400);
  assert.equal((await server.fetch(post({ towns: [town(5, { may: ['gold'] })] }), never)).status, 400);
  assert.equal((await server.fetch(post('x'.repeat(20000)), never)).status, 413);
  const r = await server.fetch(post({ towns: [town(5)] }), { ...never, LIMIT: { limit: async () => ({ success: false }) } });
  assert.equal(r.status, 429);
});

test('what is sent is cut to size', () => {
  const q = question({ day: 3, towns: Array.from({ length: 40 }, (_, k) => town(k, { name: 'A"{}<b>' + 'x'.repeat(500), purse: 'Infinity', dear: Array(99).fill('silk') })) });
  assert.equal(Object.keys(q.questions).length, 12);
  assert.ok(q.state.t0.town.length <= 40 && !/["{<]/.test(q.state.t0.town));
  assert.equal(q.state.t0.dear.length, 6);
});

test('of people: a question for each case, and the answer by person and case', async () => {
  const p = { id: 71, name: 'Ada the smith', trade: 'the smith', regard: -30, danger: ['flee', 'help', 'shout', 'watch'], haggle: ['yield', 'firm'], meet: ['snub', 'forgive', 'gold'] };
  const q = folkQuestion({ day: 4, hour: 'night', folk: [p, { ...p, id: 'x' }, ...Array(20).fill(p)] });
  assert.deepEqual(Object.keys(q.questions), ['p71_danger', 'p71_haggle', 'p71_meet']);
  assert.equal(q.state.p71.of_the_traveller, 'bears them a grudge');
  assert.deepEqual(Object.keys(q.questions.p71_meet.criteria), ['snub', 'forgive']);
  const r = await server.fetch(post({ day: 4, folk: [p] }), env(async () => ({ answers: { p71_danger: { choice: 'help', probabilities: { help: 0.7, flee: 0.3 } } } })));
  assert.deepEqual(await r.json(), { ok: true, day: 4, folk: { '71_danger': { flee: 0.3, help: 0.7 } } });
});

test('once a day: each who decides is asked about their own moves, by the facts sent', async () => {
  const f = { id: 0, of: 'tale', facts: ['The traveller has 40 gold.', 'x'.repeat(900), '<b>{"a"}'], may: ['quiet', 'omen', 'gold'] };
  const q = fateQuestion({ day: 9, fates: [f, { ...f, id: 3000, of: 'rival', may: ['road', 'rob'] }, { ...f, of: 'constructor' }, { ...f, id: 5, may: ['quiet'] }] });
  assert.deepEqual(Object.keys(q.questions), ['f0', 'f3000']);
  assert.deepEqual(Object.keys(q.questions.f0.criteria), ['quiet', 'omen']);
  assert.ok(q.state.f0.what_is_known.every((s) => s.length <= 160 && !/[<{"]/.test(s)));
  assert.equal(Object.keys(fateQuestion({ fates: Array.from({ length: 50 }, (_, id) => ({ ...f, id })) }).questions).length, 9);
  const r = await server.fetch(post({ day: 9, fates: [f] }), env(async () => ({ answers: { f0: { probabilities: { quiet: 0.25, omen: 0.75, gold: 1 } } } })));
  assert.deepEqual(await r.json(), { ok: true, day: 9, fates: { 0: { quiet: 0.25, omen: 0.75 } } });
  assert.equal((await server.fetch(post({ day: 9, fates: [] }), env(async () => assert.fail('asked')))).status, 400);
});
