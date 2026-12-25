// The decision server of Brodilka: a Cloudflare Worker that asks a decision
// model (Clef-flash, on Workers AI) what the councils of the game's towns
// would do. The game says how each town stands; this says how likely each move
// is; the game draws the lot and reckons what comes of it
// (src/economy/council.rs).
//
// The game never needs it. When the day's free allowance is used up this
// says so, and until when, and the games out there leave it alone till then
// and throw their own dice.

// What a council may do: the same moves, by the same names, as in the game.
const MOVES = {
  wait: 'Change nothing and save the money. Right for a town with no pressing need.',
  guards: 'Pay for guards on the roads, against robbers and wolves. Costs money.',
  granary: 'Buy in bread for a reserve. Right when there is little bread left.',
  fields: 'Clear new fields to grow more grain. Costs money, helps a hungry town.',
  works: 'Lend money to the workshops, to make more of what is dear. Costs money.',
  feast: 'Pay for open table for everyone. Only for a rich, well-fed, cheerful town.',
  tolls: 'Raise the tolls at the gates. Brings in money, makes trade slower.',
  free: 'Ask no tolls, to draw traders in. Costs money, makes goods cheaper.',
};
const MOST_TOWNS = 12, MOST_BYTES = 16000;

const text = (v, most) => String(v ?? '').replace(/[^\p{L}\p{N} .,;:&'’()-]/gu, ' ').slice(0, most).trim();
const num = (v, lo, hi) => (Number.isFinite(+v) ? Math.min(hi, Math.max(lo, +v)) : lo);
const list = (v, most) => (Array.isArray(v) ? v.slice(0, most).map((x) => text(x, 90)).filter(Boolean) : []);

// The question, from what the game sent: everything in it is checked and cut
// to size, and what is asked, and what may be answered, is settled here.
export function question(body) {
  const day = Math.trunc(num(body?.day, 0, 1e9));
  const state = {}, questions = {}, may = {};
  for (const t of (Array.isArray(body?.towns) ? body.towns : []).slice(0, MOST_TOWNS)) {
    const id = Math.trunc(num(t?.id, -1, 999));
    const moves = Object.keys(MOVES).filter((m) => Array.isArray(t?.may) && t.may.includes(m));
    if (id < 0 || moves.length < 2) continue;
    const key = 't' + id, name = text(t.name, 40) || 'the town';
    state[key] = {
      town: name,
      money: `${Math.round(num(t.purse, -100, 900))}% of what is usual`,
      people: `${Math.round(num(t.people, 0, 300))}% of the houses lived in`,
      bread_for_days: num(t.bread, 0, 99),
      makes: list(t.makes, 6), dear: list(t.dear, 6), cheap: list(t.cheap, 6),
      troubles: list(t.troubles, 4),
      last_time: MOVES[t.last] ? t.last : 'wait',
    };
    questions[key] = {
      type: 'choice',
      instructions: `The town council of ${name} (${key}) sits today, and settles what to do for the next five days. What would a sensible council choose, from how the town stands?`,
      criteria: Object.fromEntries(moves.map((m) => [m, MOVES[m]])),
    };
    may[key] = moves;
  }
  return { day, state, questions, may };
}

// The answer, for the game: for each town how likely each move is.
export function odds(may, answers) {
  const out = {};
  for (const [key, moves] of Object.entries(may)) {
    const a = answers?.[key];
    const p = {};
    for (const m of moves) {
      const v = +(a?.probabilities?.[m] ?? (a?.choice === m ? 1 : 0));
      if (v > 0.001) p[m] = Math.round(Math.min(1, v) * 1000) / 1000;
    }
    if (Object.keys(p).length) out[key.slice(1)] = p;
  }
  return out;
}

const midnight = (now) => { const d = new Date(now); return Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() + 1); };
// Workers AI's word for "the free day is used up" (error 4006), or for too much at once
export const usedUp = (e) => /\b4006\b|daily free allocation|neurons/i.test(String(e?.message ?? e));

let resting = 0; // until when nothing is asked of the model (this copy of the Worker's)

export default {
  async fetch(request, env) {
    const from = request.headers.get('Origin') || '';
    const allowed = (env.ORIGINS || '').split(',').map((s) => s.trim()).filter(Boolean);
    const ok = allowed.includes(from);
    const say = (status, body) => new Response(JSON.stringify(body), {
      status,
      headers: { 'Content-Type': 'application/json', 'Cache-Control': 'no-store', Vary: 'Origin', ...(ok ? { 'Access-Control-Allow-Origin': from } : {}) },
    });
    if (request.method === 'GET') return say(200, { ok: true, what: 'The decision server of Brodilka', resting: resting > Date.now() ? new Date(resting).toISOString() : null });
    if (request.method === 'OPTIONS') {
      return new Response(null, { status: 204, headers: ok ? { 'Access-Control-Allow-Origin': from, 'Access-Control-Allow-Methods': 'POST', 'Access-Control-Allow-Headers': 'Content-Type', 'Access-Control-Max-Age': '86400' } : {} });
    }
    if (request.method !== 'POST') return say(405, { ok: false, why: 'method' });
    if (!ok) return say(403, { ok: false, why: 'origin' });
    if (resting > Date.now()) return say(503, { ok: false, why: 'used up', until: resting });
    // (no one player is to use up everybody's day)
    if (env.LIMIT) {
      const { success } = await env.LIMIT.limit({ key: request.headers.get('CF-Connecting-IP') || 'nobody' });
      if (!success) return say(429, { ok: false, why: 'too often' });
    }
    let body;
    try {
      const s = await request.text();
      if (s.length > MOST_BYTES) return say(413, { ok: false, why: 'too long' });
      body = JSON.parse(s);
    } catch (_) { return say(400, { ok: false, why: 'not JSON' }); }
    const q = question(body);
    if (!Object.keys(q.questions).length) return say(400, { ok: false, why: 'nothing asked' });
    const flash = env.MODEL !== 'clef';
    try {
      const r = await env.AI.run(flash ? '@cf/cloudflare/clef-flash' : '@cf/cloudflare/clef', {
        model: flash ? 'clef-flash' : 'clef', state: q.state, questions: q.questions,
      });
      return say(200, { ok: true, day: q.day, towns: odds(q.may, r?.answers) });
    } catch (e) {
      if (usedUp(e)) {
        resting = midnight(Date.now());
        return say(503, { ok: false, why: 'used up', until: resting });
      }
      console.error(e);
      return say(502, { ok: false, why: 'the model did not answer' });
    }
  },
};
export const wake = () => { resting = 0; }; // (for the tests)
