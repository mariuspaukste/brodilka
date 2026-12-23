-- Two neighbours, one stone, and who has been moving it.
local reeve, a, b = person "{REEVE}", person "{A}", person "{B}"
local STONE = {STONE}

local function due()
  return done "{T2}" and day() > (kept("{T2}", "day") or 0)
end
local function begin(first, other)
  stage(1)
  build("Standing stone", STONE)
  journal(first .. " and " .. other .. " of {TOWN} each say the other moves the boundary stone by night. Hear them both, and look at the stone.")
  mark("the boundary stone", STONE)
end
local function hear(who, other, key, tale)
  who:topic(function()
    if done() then return end
    if begun() then return "The boundary stone" end
    if due() then return "Thou hast mud to the elbows" end
  end, function()
    if stage() >= 3 then
      say(key == "a" and "\"Well?\" says {A}. \"Hast thou caught anybody?\"" or "\"Well?\" says {B}. \"Is it as I said?\"")
      say "It is the reeve who should be told; and it wants some thinking about how."
      return
    end
    tale()
    keep[key] = true
    if not begun() then begin(who.name, other.name) end
    if keep.a and keep.b then
      journal "{A} and {B} tell the same tale, turned about. The stone moves at night. Somebody should be there when it does."
    end
  end)
end
hear(a, b, "a", function()
  say "\"Three nights running,\" says {A}. \"I set that stone myself. I know where it goes. And in the morning it is a yard into my beans, and {B} is standing there, looking as if beans were news.\""
  say "\"I moved it back. Of course I moved it back! With my own hands. And I shall tomorrow.\""
end)
hear(b, a, "b", function()
  say "\"I will say nothing against {A},\" says {B}, \"who is a thief. Every morning it is a yard further my way. Every morning I put it right. I am getting shoulders like an ox.\""
  say "\"My father shared a well with that family. I would not share a cold with them.\""
end)

reeve:topic(function()
  if done() then return end
  if stage() == 3 then return "I know who moves the stone" end
  return begun() and "{A} and {B}"
end, function()
  if stage() < 3 then
    say "\"Do not ask me,\" says {REEVE}. \"I have to live here. If I say it is {A}, I lose {B}'s family, and if I say it is {B}, I lose {A}'s. I had hoped that somebody with no beans at all would look into it.\""
    return
  end
  say "\"Well?\" says {REEVE}. They are both there, a careful distance apart, and most of the town has found something to mend nearby."
  local n = choose("It is {A}", "It is {B}", "It is your children", "Nobody moves it. The ground does")
  if n <= 2 then
    local who, wronged = "{A}", "{B}"
    if n == 2 then who, wronged = "{B}", "{A}" end
    say(who .. " says nothing at all. It is " .. wronged .. " who goes white. \"I did not think it was really so,\" says " .. wronged .. ", slowly. \"I only said it.\"")
    say "That night the stone does not move. Two small people have been told not to go out any more, and neither of them has said why it matters."
    keep.ending = "blame"
    karma(-120) give("gold", 60)
    _fortune({SLOT}, -3)
    finish("It was settled that " .. who .. " had moved the stone. It was wrong, and two children know it, and a cart has been seen being loaded.")
  elseif n == 3 then
    say "There is a dreadful pause. Then {A} says, \"Mine is in bed by eight,\" and {B} says, \"So is mine,\" and they look at one another for the first time in a month."
    say "\"The old pear tree,\" says {B}. \"It is on the line,\" says {A}. \"It would be on both sides,\" says {B}, \"if one moved it a yard...\" \"And then a yard,\" says {A}."
    scene(function()
      camera(STONE)
      say "They go out to the stone together, and it takes the two of them to lift it, and there is some discussion of where it should go."
      sound "thud"
      say "It is under the pear tree now, lying down. It makes a very good bench, for two, if they are small."
      camera()
      keep.ending = "bench"
      clear(STONE)
      give("gold", 150) give("{GIFT}", 3) fame(80) karma(300)
      _fortune({SLOT}, 2)
      keep.day = day()
      finish "{A} and {B} of {TOWN} have no wall between them, and a bench. The beans are held to have suffered."
    end)
    return
  else
    say "\"The ground,\" says {A}. \"The ground?\" says {B}. They both look at it, hard, as if it might be asked to leave."
    say "\"I knew it,\" says {A}; and {B} says, \"I always said so.\" At the edge of the crowd two small people let out their breath; and one of them, very gravely, winks."
    keep.ending = "ground"
    give("gold", 120) fame(50) karma(120)
    _fortune({SLOT}, 1)
    finish "The boundary stone of {TOWN} moves of itself. {A} and {B} are agreed on it, and go out together each morning to put it back."
  end
  keep.day = day()
end)

local function watch()
  if keep.seen then return end
  keep.seen = true
  scene(function()
    camera(STONE)
    say "The lights go out in both houses; first one, and then, as if it had been waiting for that, the other."
    say "It is nearly midnight when somebody comes. It is not a very tall somebody. It has a rope, and it sits down on the stone, and waits. After a while another comes, from the other side, with half a loaf."
    say "\"Which way tonight?\" says the first. \"Mine,\" says the second. \"It was thine last time.\" They put the rope round, and lean."
    sound "creak"
    say "\"If it is in the middle of the tree,\" says the first, when they have their breath back, \"then nobody can say it is the wrong side.\" They have been at it for a week. They have it, thou wouldst say, very nearly."
    local n = choose("Say nothing, and go away softly", "Good evening")
    if n == 2 then
      say "There is a small shriek, and then a large silence. \"Art thou going to tell?\" says somebody, at last. \"They do not let us, else. Since the beans.\""
    end
    camera()
    stage(3)
    journal "It is the children of {A} and {B} who move the stone, so that the pear tree may be on both sides of it. The reeve must be told something."
    mark("{REEVE}", reeve:spot())
  end)
end
every(1, function()
  if stage() ~= 1 and stage() ~= 2 then return end
  if not near(STONE, 4) then keep.late = nil return end
  if night() then watch() return end
  if keep.late then return end
  keep.late = true
  scene(function()
    say "There is the stone, and, a yard off, the hole that it stood in yesterday; and a yard from that, the hole of the day before. It looks less like a theft than like a dance."
    say "In the mud there are the boots of {A}, and the boots of {B}, going round and round. And there is something else, that is smaller, and had no boots on."
    if choose("Wait here for the night", "Come back after dark") == 1 then
      fade(1)
      till(23)
      fade(0)
      keep.late = nil
    end
  end)
end)
