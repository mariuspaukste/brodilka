# The decision server

A small Cloudflare Worker that lets a decision model (Clef-flash, on Workers AI)
choose what the town councils of Brodilka do, its townsfolk, the two thrones, the
player's rival, and what the player's own tale has in it next. **The game does not need it**:
without it, or when it is slow, away, or has used up the day's free allowance,
they go by the game's own arithmetic and dice.

## Put it online, from a browser

1. Make a free account at <https://dash.cloudflare.com>, or sign in.
2. Go to **Workers & Pages**, make a new one, and choose to **import a repository**.
   Let Cloudflare see `brodilka` on GitHub, and pick it.
3. Set the **root directory** to `server`. Leave the build command empty; the
   deploy command is `npx wrangler deploy`. The name is `brodilka`.
4. Deploy. Its address is like `https://brodilka.<your-name>.workers.dev`.
   Opened in a browser it says `"ok": true`.

From then on it is put online again by itself with each change to the repository.
If it was made another way it is not: join it to the repository under its
**Settings → Builds → Connect** (branch `main`), with the same root directory. The page at its address says
under `asks` what it can be asked; an old one does not say `fates`. (The game
gets on with an old one: it decides for itself what that does not know of.)

## Join the game to it

In the game's console (the `~` key, or Help → Console):

    mind https://brodilka.<your-name>.workers.dev

This is for the one device, to try it. For everybody, put the same address in
`MIND_AT` in `web/main.js`. `mind` alone says how it is doing, `mind off` stops
asking, and `economy council` says what each council has settled on, and whether
by the server or the dice; `folk` says the same of the people near you, and
`fates` of what is settled once a day.

## What it costs

On Cloudflare's **free** plan it cannot cost anything: when the day's allowance
is gone the model stops answering till midnight UTC, and the games throw dice.
On a **paid** plan there is no such stop, and what is over the allowance is
billed.

So that no one player uses up the day of all the rest, one address may ask ten
questions a minute, and 300 in a day (`SHARE` in `wrangler.toml`): some hours of
play. After that the games there throw dice till midnight UTC, and `mind` in the
console says so, while everybody else is still advised. People behind one address (a
household, some phone companies) have one share between them. The counting is done by
a Durable Object for each address, which the free plan has too; it is made by itself
when the server is put online. The server's page says under `share` how large it is;
`null` means that there are no counters.

## What is sent

How the towns stand (their names, money, bread, troubles, who rules them, and how
they are with one neighbour, a war included), and of up to five
townsfolk near the player their name, trade and how much they like the player.
Once in a day of the game, also some short sentences on how the player does (such as
"The traveller has a full purse"), how the two thrones stand, what has passed between
the player and their rival, and how it is between some of the townsfolk.

Nothing says who the player is, and nothing of this is kept. What is kept is how many
questions an address has asked today, under a scrambled name for the address (a hash), till midnight UTC.
Cloudflare sees the address itself, as any web server does.

## Tests

    node --test

They use a stand-in for the model; nothing is sent anywhere.
