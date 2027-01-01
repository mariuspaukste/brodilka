// The decision server of Brodilka: a Cloudflare Worker that asks a decision
// model (Clef-flash, on Workers AI) what the councils of the game's towns
// would do, its townsfolk, and those who settle something once a day: the
// storyteller, the two thrones, the player's rival. The game says how each stands; this says how
// likely each move is; the game draws the lot and reckons what comes of it
// (src/economy/council.rs, src/game/hearts.rs, src/fates.rs).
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
// What is decided once a day by somebody else (src/fates.rs): who asks, and
// what each may do. The game sends the facts, in short plain sentences.
const FATES = {
  tale: {
    ask: 'The storyteller of a grim old fantasy game settles what one traveller meets with tomorrow. A good tale goes up and down: after danger, rest or kindness; after long quiet, something happens; and not the same thing twice running. What comes next?',
    moves: {
      quiet: 'Nothing happens. Right after a hard day, or when the traveller has enough to do.',
      beset: 'A merchant is set upon by robbers near the traveller, who may come to help. For a traveller who is well and has had some quiet.',
      hurt: 'Somebody lies wounded by the road and asks for a bandage. A small kindness to do.',
      hungry: 'A hungry family from a town in trouble asks for bread. Right when a town near by suffers.',
      gift: 'A messenger brings something useful from somebody grateful. For a traveller who has had bad luck, is poor or has been killed.',
      omen: 'An old woman tells the traveller something true about what is to come. Right when something is brewing.',
      robbers: 'Robbers come after the traveller themselves. For a rich, strong traveller who has had it easy.',
      woe: 'A misfortune falls on a town near by. Only after long quiet, when no town there is in trouble.',
      plenty: 'Good fortune comes to a town near by. Right when that country has had much misfortune.',
      raid: 'A warband of monsters marches on a town. For a strong traveller, after long quiet.',
    },
  },
  lotus: {
    ask: 'Empress Sujavani of the Lotus Throne is kind, patient and brave, and wins towns by being of use to them. Her enemy is Emperor Vanth, who buys up debts. What does she do next?',
    moves: {
      rice: 'Send rice and help to a town in trouble. Her usual way, when somebody is in need.',
      ships: 'Send her white ships after the pirates. Right when the pirates are strong.',
      pay: 'Pay off what one of the Emperor\u2019s towns owes, and set it free.',
      lamps: 'Hold a feast of lamps in a town that is nobody\u2019s, to win its friendship. Right in quiet times.',
      host: 'March soldiers to one of the Emperor\u2019s towns. She hates to do it. Only when she is losing and nothing else has helped.',
      thank: 'Send a present to the traveller, who has served her well.',
      truce: 'Offer the Emperor a truce. Right when both are tired and it hangs level.',
      rest: 'Wait, and gather strength.',
    },
  },
  counted: {
    ask: 'Emperor Ozmar Vanth of the Counted is cold, polite and patient, and conquers with ledgers and debts, never in a temper. His enemy is Empress Sujavani, who helps people for nothing. What does he do next?',
    moves: {
      buy: 'Buy up the debts of a poor town, so that it is his. His usual way.',
      letters: 'Give the pirates letters that let them rob his enemies. Right when the pirates are weak.',
      corner: 'Buy up all the bread in a town that is not his, so that it must come to him. When no town is poor enough to buy.',
      whisper: 'Spread a lie that makes two neighbouring towns hate each other.',
      levy: 'Squeeze more gold out of the towns he has. When he has many of them.',
      price: 'Put a price on the head of the traveller, who has served the Empress and cost him money.',
      truce: 'Offer the Empress a truce, to win time. Right when he is losing.',
      rest: 'Do nothing, and let the interest add up.',
    },
  },
  rival: {
    ask: 'Another adventurer goes the same roads as the traveller, is proud and quick, and forgets nothing the traveller has done. What do they do next?',
    moves: {
      road: 'Go on to another town, about their own business.',
      deed: 'Set right a trouble in this country before the traveller does, for the fame of it.',
      join: 'Offer to ride with the traveller for a day. For somebody who likes them.',
      gift: 'Send the traveller something useful. For a friend.',
      boast: 'Tell a whole tavern how much better they are. For a proud rival with no great quarrel.',
      slander: 'Tell ugly stories about the traveller. For somebody who bears a grudge.',
      challenge: 'Challenge the traveller to an honest duel. For an equal, or to settle a quarrel.',
      rob: 'Steal from the traveller. Only for somebody who hates them.',
      mend: 'Make up the quarrel, and give back what was taken. When the quarrel has gone on long enough.',
    },
  },
  bond: {
    ask: 'Two townsfolk of a small old town see one another every day. What becomes of it now? Most days nothing does; but it should make a good story over the weeks.',
    moves: {
      nothing: 'It goes on as it was.',
      befriend: 'They become friends.',
      court: 'One of them begins to court the other.',
      wed: 'They marry. After they have been courting for some days.',
      quarrel: 'They fall out. Likelier in hungry or frightened times, or when one is in debt.',
      mend: 'They make up their quarrel.',
      part: 'One of them leaves town for a while. After a bitter quarrel, or when times are bad.',
    },
  },
};
const MOST_TOWNS = 12, MOST_FOLK = 5, MOST_FATES = 9, MOST_FACTS = 12, MOST_BYTES = 16000;

const text = (v, most) => String(v ?? '').replace(/[^\p{L}\p{N} .,;:&'’()%-]/gu, ' ').slice(0, most).trim();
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
      instructions: `The town council of ${name} (${key}) sits today, and settles what to do for the next three days. What would a sensible council choose, from how the town stands?`,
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

// The same, of what is decided once a day: one question for each who decides.
export function fateQuestion(body) {
  const day = Math.trunc(num(body?.day, 0, 1e9));
  const state = {}, questions = {}, may = {};
  for (const f of (Array.isArray(body?.fates) ? body.fates : []).slice(0, MOST_FATES)) {
    const id = Math.trunc(num(f?.id, -1, 99999));
    const of = Object.hasOwn(FATES, f?.of) ? FATES[f.of] : null;
    if (id < 0 || !of) continue;
    const moves = Object.keys(of.moves).filter((m) => Array.isArray(f.may) && f.may.includes(m));
    if (moves.length < 2) continue;
    const key = 'f' + id;
    state[key] = { what_is_known: (Array.isArray(f.facts) ? f.facts : []).slice(0, MOST_FACTS).map((x) => text(x, 160)).filter(Boolean) };
    questions[key] = {
      type: 'choice',
      instructions: `${of.ask} (Go by what is known in ${key}.)`,
      criteria: Object.fromEntries(moves.map((m) => [m, of.moves[m]])),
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

// ------------------------------------------------ each player's share of a day
// The day's free allowance is for everybody who plays. One address may have so
// many questions of it (some hours of play), and then the games there go by
// their own dice till midnight, while the others are still advised. Each address
// has a little counter of its own (a Durable Object), under a scrambled name, which
// forgets its count when the day is over.
const SHARE = 300;
export const share = (env) => (+env.SHARE > 0 ? Math.floor(+env.SHARE) : SHARE);

// Who is asking: the address; of the long kind (IPv6) its first half, which is
// one household's, as the rest may change from one hour to the next.
export function asker(ip) {
  const s = (ip || 'nobody').toLowerCase();
  if (!s.includes(':') || s.startsWith('::ffff:')) return s;
  const [head, tail] = s.split('::');
  const a = head ? head.split(':') : [], b = tail ? tail.split(':') : [];
  const all = tail === undefined ? a : [...a, ...Array(Math.max(0, 8 - a.length - b.length)).fill('0'), ...b];
  return all.slice(0, 4).map((w) => w.replace(/^0+(?=.)/, '')).join(':') + '::';
}
async function scrambled(who) {
  const h = await crypto.subtle.digest('SHA-256', new TextEncoder().encode('brodilka ' + who));
  return [...new Uint8Array(h)].slice(0, 16).map((b) => b.toString(16).padStart(2, '0')).join('');
}
export class Share {
  constructor(state) { this.store = state.storage; }
  // one question more, if there is one left: how many are, or -1
  async fetch(request) {
    const most = +new URL(request.url).searchParams.get('most');
    const ends = midnight(Date.now());
    const had = await this.store.get('day');
    const n = had && had.ends === ends ? had.n : 0;
    if (n >= most) return new Response('-1');
    await this.store.put('day', { ends, n: n + 1 });
    if (!n) await this.store.setAlarm(ends);
    return new Response(String(most - n - 1));
  }
  async alarm() { await this.store.deleteAll(); }
}
// How many questions this asker has left after this one; -1 if it may not ask.
// (When the counters themselves are away nobody is turned off for it.)
async function left(env, who) {
  if (!env.SHARES) return null;
  try {
    const one = env.SHARES.get(env.SHARES.idFromName(await scrambled(who)));
    const n = +(await (await one.fetch(`https://share/?most=${share(env)}`)).text());
    return Number.isFinite(n) ? n : null;
  } catch (e) { console.error(e); return null; }
}

export default {
  async fetch(request, env) {
    const from = request.headers.get('Origin') || '';
    const allowed = (env.ORIGINS || '').split(',').map((s) => s.trim()).filter(Boolean);
    const ok = allowed.includes(from);
    const say = (status, body) => new Response(JSON.stringify(body), {
      status,
      headers: { 'Content-Type': 'application/json', 'Cache-Control': 'no-store', Vary: 'Origin', ...(ok ? { 'Access-Control-Allow-Origin': from } : {}) },
    });
    if (request.method === 'GET') return say(200, { ok: true, what: 'The decision server of Brodilka', version: 5, asks: ['towns', 'envoys', 'folk', 'fates'], share: env.SHARES ? share(env) : null, resting: resting > Date.now() ? new Date(resting).toISOString() : null });
    if (request.method === 'OPTIONS') {
      return new Response(null, { status: 204, headers: ok ? { 'Access-Control-Allow-Origin': from, 'Access-Control-Allow-Methods': 'POST', 'Access-Control-Allow-Headers': 'Content-Type', 'Access-Control-Max-Age': '86400' } : {} });
    }
    if (request.method !== 'POST') return say(405, { ok: false, why: 'method' });
    if (!ok) return say(403, { ok: false, why: 'origin' });
    if (resting > Date.now()) return say(503, { ok: false, why: 'used up', until: resting });
    // (no one player is to use up everybody's day)
    const who = asker(request.headers.get('CF-Connecting-IP'));
    if (env.LIMIT) {
      const { success } = await env.LIMIT.limit({ key: who });
      if (!success) return say(429, { ok: false, why: 'too often' });
    }
    let body;
    try {
      const s = await request.text();
      if (s.length > MOST_BYTES) return say(413, { ok: false, why: 'too long' });
      body = JSON.parse(s);
    } catch (_) { return say(400, { ok: false, why: 'not JSON' }); }
    const folk = Array.isArray(body?.folk);
    const fates = Array.isArray(body?.fates);
    const q = folk ? folkQuestion(body) : fates ? fateQuestion(body) : question(body);
    if (!Object.keys(q.questions).length) return say(400, { ok: false, why: 'nothing asked' });
    if (await left(env, who) === -1) return say(429, { ok: false, why: 'thy share of today is used up', until: midnight(Date.now()) });
    const flash = env.MODEL !== 'clef';
    try {
      const r = await env.AI.run(flash ? '@cf/cloudflare/clef-flash' : '@cf/cloudflare/clef', {
        model: flash ? 'clef-flash' : 'clef', state: q.state, questions: q.questions,
      });
      if (folk) return say(200, { ok: true, day: q.day, folk: odds(q.may, r?.answers) });
      if (fates) return say(200, { ok: true, day: q.day, fates: odds(q.may, r?.answers) });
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
