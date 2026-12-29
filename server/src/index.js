// The decision server of Brodilka: a Cloudflare Worker that asks a decision
// model (Clef-flash, on Workers AI) what the councils of the game's towns
// would do, and its townsfolk. The game says how each stands; this says how
// likely each move is; the game draws the lot and reckons what comes of it
// (src/economy/council.rs, src/game/hearts.rs).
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
  quarantine: 'Shut the gates to a fever: caravans are looked over and the sick turned back. Slows trade.',
  physic: 'Pay for medicine, so that the shelves are full. Right in a fever, or when one is near. Costs money.',
};
// Who may rule a council (src/economy/polity.rs), and what they are like.
const HOUSES = {
  guild: 'the Guild: merchants, who want open gates, busy workshops and pacts',
  commons: 'the Commons: plain people, who want bread first, fields and a feast',
  shields: 'the Shields: soldiers, who want guards and tolls, and take offence at neighbours',
  healers: 'the Healers: who want medicine and clean wells, shut the gates to fevers and help others',
};
// And what a council may do about one neighbour.
const ENVOYS = {
  nothing: 'Leave things with the neighbour as they are. Right when there is no strong feeling.',
  pact: 'Offer a pact with low tolls between the two. For a neighbour one thinks well of.',
  embargo: 'Turn back everything that comes from the neighbour. For a town one cannot forgive.',
  relief: 'Send the neighbour medicine or bread for nothing. For a neighbour in need.',
  war: 'Declare war on the neighbour. Only for bitter hatred, a fierce council, and a town strong enough to win.',
  peace: 'Make peace. Right when the war is long, or goes badly, or the people are hungry.',
};
const thinks = (v) => (v > 45 ? 'fast friends' : v > 15 ? 'on good terms' : v > -15 ? 'civil' : v > -45 ? 'on bad terms' : 'bitter enemies');
// What one of the townsfolk may do (src/game/hearts.rs): when a monster comes
// near; when the traveller asks for a better price; and when the traveller,
// about whom they feel strongly, comes by.
const FOLK = {
  danger: {
    flee: 'Run away from it. What most people do who are not used to fighting.',
    help: 'Stand and throw stones at it. For the brave, and for friends of the traveller.',
    shout: 'Stay and shout for others to come and help.',
    watch: 'Stand frozen and stare at it. For the timid, the strange and the drunk.',
  },
  haggle: {
    yield: 'Come down a good deal. For a friend, or someone soft-hearted.',
    little: 'Come down a little. The usual end of polite haggling.',
    firm: 'Keep to the price. For the proud, the strict and the busy.',
    offended: 'Take it as an insult and ask more. For who dislikes the traveller.',
  },
  meet: {
    greet: 'Greet the traveller warmly.',
    gift: 'Give the traveller a small present. For a dear friend.',
    snub: 'Turn away without a word.',
    tell: 'Warn the neighbours about the traveller. For who bears a deep grudge.',
    forgive: 'Let the old quarrel go. For who was only a little hurt.',
  },
};
const ASKS = {
  danger: 'A monster has come close, a few steps away. What would they most likely do?',
  haggle: 'The traveller asks for a better price in their shop. What would they most likely do?',
  meet: 'The traveller comes by in the street. What would they most likely do?',
};
const MOST_TOWNS = 12, MOST_FOLK = 5, MOST_BYTES = 16000;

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
    if (HOUSES[t.rules]) {
      state[key].ruled_by = HOUSES[t.rules];
      state[key].ruled_for_days = Math.trunc(num(t.reign, 0, 9999));
      questions[key].instructions += ' Mind who rules it.';
    }
    const n = t.neighbour;
    const ways = Object.keys(ENVOYS).filter((m) => Array.isArray(n?.may) && n.may.includes(m));
    if (ways.length < 2) continue;
    const other = text(n.name, 40) || 'the neighbour';
    state[key].neighbour = { name: other, terms: thinks(num(n.feeling, -100, 100)), has_a_fever: n.fever === true, bread_for_days: num(n.bread, 0, 99) };
    if (HOUSES[n.rules]) state[key].neighbour.ruled_by = HOUSES[n.rules];
    state[key].neighbour.strength = `${Math.round(num(n.strength, 0, 999))}% of our own`;
    if (Array.isArray(n.war)) state[key].neighbour.at_war_with_us = { days: Math.trunc(num(n.war[0], 0, 9999)), we_are: num(n.war[1], -100, 100) > 15 ? 'winning' : num(n.war[1], -100, 100) < -15 ? 'losing' : 'getting nowhere' };
    const e = 'e' + id;
    questions[e] = {
      type: 'choice',
      instructions: `The town council of ${name} (${key}) has its neighbour ${other} before it. What would those who rule ${name} do about ${other}?`,
      criteria: Object.fromEntries(ways.map((m) => [m, ENVOYS[m]])),
    };
    may[e] = ways;
  }
  return { day, state, questions, may };
}

const feels = (r) => (r >= 60 ? 'loves them as a friend' : r >= 20 ? 'likes them' : r > -20 ? 'has no strong feeling about them' : r > -50 ? 'bears them a grudge' : 'cannot bear the sight of them');

// The same, of people near the traveller: one question for each person and
// each case the game asks about.
export function folkQuestion(body) {
  const day = Math.trunc(num(body?.day, 0, 1e9));
  const state = {}, questions = {}, may = {};
  for (const p of (Array.isArray(body?.folk) ? body.folk : []).slice(0, MOST_FOLK)) {
    const id = Math.trunc(num(p?.id, -1, 4294967295));
    if (id < 0) continue;
    const who = 'p' + id, name = text(p.name, 40) || 'someone';
    for (const c of Object.keys(FOLK)) {
      const moves = Object.keys(FOLK[c]).filter((m) => Array.isArray(p[c]) && p[c].includes(m));
      if (moves.length < 2) continue;
      state[who] = { name, trade: text(p.trade, 40), of_the_traveller: feels(num(p.regard, -100, 100)) };
      questions[`${who}_${c}`] = {
        type: 'choice',
        instructions: `${name} (${who}) lives in a grim old fantasy land; it is ${body.hour === 'night' ? 'night' : 'day'}. ${ASKS[c]}`,
        criteria: Object.fromEntries(moves.map((m) => [m, FOLK[c][m]])),
      };
      may[`${who}_${c}`] = moves;
    }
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
    if (request.method === 'GET') return say(200, { ok: true, what: 'The decision server of Brodilka', version: 3, asks: ['towns', 'envoys', 'folk'], resting: resting > Date.now() ? new Date(resting).toISOString() : null });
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
    const folk = Array.isArray(body?.folk);
    const q = folk ? folkQuestion(body) : question(body);
    if (!Object.keys(q.questions).length) return say(400, { ok: false, why: 'nothing asked' });
    const flash = env.MODEL !== 'clef';
    try {
      const r = await env.AI.run(flash ? '@cf/cloudflare/clef-flash' : '@cf/cloudflare/clef', {
        model: flash ? 'clef-flash' : 'clef', state: q.state, questions: q.questions,
      });
      if (folk) return say(200, { ok: true, day: q.day, folk: odds(q.may, r?.answers) });
      // (the towns, and what they would do about a neighbour, each by the town's number)
      const of = (c) => odds(Object.fromEntries(Object.entries(q.may).filter(([k]) => k[0] === c)), r?.answers);
      const envoys = of('e');
      return say(200, { ok: true, day: q.day, towns: of('t'), ...(Object.keys(envoys).length ? { envoys } : {}) });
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
