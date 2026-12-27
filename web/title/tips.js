// Under the loading bar: the name of the land in the picture, and something
// about it that is true (README.md says where each is from; keep it so).
// The next comes after a while, or at a tap. Each land begins where it left off.
(() => {
  const TIPS = {
    ardun: ['Ardun', [
      'The night is long for those who stay awake. A bed at an inn is twenty gold, and safe.',
      'Every seventh night the moon rises red. What is slain under it gives up twice its gold.',
      'What kills thee takes a name, and half thy gold. Slay it, and all it took is there.',
      'A hut on hen\u2019s legs will kneel, if it is asked. If it is struck, it kicks.',
      'Queen Edlin made the peace with the elves by losing to them at chess, eleven years running, on purpose.',
      'The school-books have an eighth king and a tenth. It is thought better not to ask.',
      'Mark a rune at thine own door, and home is always a spell away.',
      'Good fishers now and then pull up a treasure map. Now and then it is a boot.',
      'A lantern stops thee stumbling in the dark. Brigands can see it too.',
      'Never tell a witch that her house is ugly, unless thou wouldst like to be a hen.',
    ]],
    lotus: ['The Lotus Isle', [
      'No moongate opens on the Sundered Sea. Ask for Perpetua, by the longship\u2019s jetty in the North.',
      'Empress Sujavani wins a town by being of use to it: rice, a lamp, somebody who knows about dykes.',
      'Ozmar Vanth buys what a town owes, and then the town is his. It can be bought free again.',
      'The stronger the pirates are, the dearer things are in the towns, and the cheaper on the quay at Port Sorrow.',
      'In Reckoning there are eleven thousand ledgers. Thou art probably in one.',
      'The people of Halcyon were carried off there by pirates, and found that they liked it.',
      'The library has two old tales, of a bowl of rice and milk and of a pearl in a water-clock.',
    ]],
    desert: ['The Burning Sea', [
      'The worms come to running feet. Stand still, get onto stone, or play a tune.',
      'Emberspice blooms where a worm has turned the sand. Walk over it to gather it. Walk.',
      'The greatest of the Three Kings has a dark doorway in its eastern face. One can go in.',
      'Milh is a city built of salt. Nobody there has ever asked for the salt.',
      'Caravans for the Burning Sea leave by the east gate of Shabwa. A place is forty gold.',
      'Three peoples live here in tents: the blue-veiled Azraq, the People of the Drum, and the Glass People.',
      'There are lamps behind the coloured windows of Shabwa. Go in by night to see it.',
    ]],
    hrimland: ['Hrimland', [
      'The longship sails from the jetty on the North\u2019s northern shore. A night and a day, forty gold.',
      'At the Howes, by night, a blue light stands wherever there is gold.',
      'In a mound at the Howes the old jarl sits in his longship still. His household walks.',
      'At Skarvik there is a puffin on every ledge, and whales out in the bay.',
      'The northern lights want a clear night. So does everybody who came to see them.',
      'There are hot springs among the snow. Look for the steam.',
      'A fire keeps off the cold, and makes the beasts think twice.',
    ]],
    velaquara: ['Velaquara', [
      'A bell tolls under the water by night. The priestess of the Tide Temple can tell thee whose.',
      'The watch keeps every street of the city but those of the Sunken Ward.',
      'The monkeys will have the food out of thy pack. One that has eaten lets thee be a while.',
      'The capybaras of the Garden of a Thousand Birds will not be hurried.',
      'Tap a steam carriage to climb aboard, and drag to drive it.',
      'Tap a powder keg to light its fuse. Then go and stand somewhere else.',
      'There is an easel in the library on Lantern Quay, with a great many pictures behind it.',
    ]],
    china: ['China', [
      'There is one gate in the Great Wall, the Jade Gate. Beyond it are the steppe and the nomads.',
      'Far out in the dunes of the Gobi there is a spring in the shape of a new moon.',
      'The dragon kilns of Jingdezhen climb the hill, and have fire in their mouths day and night.',
      'Buy a thing in the city that makes it, and sell it in one that does not.',
      'The Garden of the Humble Clerk, in Suzhou, is behind a wall with a round door.',
      'There are pandas in the western bamboo. There are also tigers.',
      'The pagoda of Chang\u2019an stands seven storeys high. Look for it in the south-east.',
    ]],
    nyanza: ['Nyanza', [
      'Walk, and most beasts will let thee by. Run, and they are off.',
      'Elephants, buffalo, rhinos and gorillas run from nobody.',
      'The lions sleep all day, and hunt at dusk.',
      'The herds go down to the water early and late. So do those who eat them.',
      'When one flamingo goes up, they all go up.',
      'The walls of Dzimba are granite, laid without mortar. They have not noticed.',
      'The falls are called the Smoke that Sings. Thou wilt hear why.',
    ]],
  };
  const box = document.getElementById('ldtip'), over = document.getElementById('loading');
  const land = document.documentElement.dataset.land;
  if (!box || !TIPS[land]) return;
  const [name, tips] = TIPS[land], key = 'brodilka.tips';
  let at = {};
  try { at = JSON.parse(localStorage.getItem(key)) || {}; } catch (e) { /* private window */ }
  let n = Number(at[land]) || 0, timer = 0;
  const b = document.createElement('b'), t = document.createElement('span');
  b.textContent = name;
  box.append(b, t);
  function next() {
    clearTimeout(timer);
    if (!over.classList.contains('hidden')) {
      t.textContent = tips[n % tips.length];
      n = (n + 1) % tips.length;
      at[land] = n;
      try { localStorage.setItem(key, JSON.stringify(at)); } catch (e) { /* the same */ }
    }
    timer = setTimeout(next, 8000);
  }
  over.addEventListener('pointerdown', next);
  next();
  // nothing runs on behind the game
  new MutationObserver(() => {
    if (over.classList.contains('hidden')) clearTimeout(timer);
    else next();
  }).observe(over, { attributes: true, attributeFilter: ['class'] });
})();
