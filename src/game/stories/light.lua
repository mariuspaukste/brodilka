-- A light that answers the new one, from where nobody lives.
local reeve = person "{REEVE}"
local FAR = {FAR}

reeve:topic(function()
  if done() then return end
  if begun() then return "The other light" end
  local size, mark = _town({SLOT})
  if mark and done "{T3}" and day() > (kept("{T3}", "day") or 0) then return "Thou art not looking at the {MARK}" end
end, function()
  if stage() == 3 then
    say "Thou tellest it, and {REEVE} listens to the end, which is not usual."
    if keep.ending == "answered" then
      say "\"There was a town here before,\" says {REEVE}. \"One finds walls, digging. I never liked to say. I thought that people would not come.\" The reeve looks up at the {MARK}. \"He kept it lit. All that while. He must have thought us very slow.\""
      give("gold", 220) give("{GIFT}", 3) fame(120) karma(300)
      _fortune({SLOT}, 2)
      finish "The first town here had a light, and a keeper who would not leave it till it was answered. It has been answered. {TOWN} burns one lamp more than it needs."
    elseif keep.ending == "out" then
      say "\"Put out,\" says {REEVE}. \"Yes. That is best.\" And, after a while: \"Only the {MARK} looks different, now, of a night. As if it were talking to itself.\""
      give("gold", 160) fame(60)
      finish "There is no light beyond {TOWN} any more. Nobody goes up the {MARK} alone."
    else
      say "\"Then let it burn,\" says {REEVE}. \"Everything ought to have somebody to wave to.\""
      give("gold", 160) give("{GIFT}", 2) fame(80) karma(150)
      _fortune({SLOT}, 1)
      finish "There is a light beyond {TOWN}, with somebody to keep it. On clear nights the two of them say good evening."
    end
    keep.day = day()
    unmark()
    return
  end
  if begun() then
    say "\"After dark. By day there is nothing there at all, I have looked till my eyes ran.\""
    return
  end
  say "\"The watch saw it first,\" says {REEVE}. \"The night that we lit the {MARK}. A light, a long way off, where there is nobody. We thought that it was a star, till it answered.\""
  say "\"Three short,\" says the reeve, \"and one long. Then it waits. I have not told anyone what I think, which is that it is waiting for us.\""
  if choose("I will go and see, by night", "Perhaps it is only polite") == 1 then
    stage(1)
    journal "Since the {MARK} of {TOWN} was lit, another light answers it by night, three short and one long, from where nobody lives. Go there after dark."
    mark("the other light", FAR)
    say "\"Take a lantern,\" says {REEVE}. \"And if it is somebody, say... say that we are sorry to be so late.\""
  else
    say "\"Then it is politer than we are,\" says {REEVE}, \"for we have not said a word.\""
  end
end)

local function keeper()
  scene(function()
    camera(FAR)
    say "There are stones in the grass, in a ring; the bottom of something that was tall. In the middle, on nothing at all, about as high as a man could hold it, there is a light."
    say "Three short. One long. One can see the hand now, and nearly the sleeve. He is looking past thee, at the {MARK}."
    say "\"They said that they would light one when they came to the other side,\" he says. \"So as I should know that they were safe. It has been a bad night. I expect they stopped for the children.\""
    local n = choose("They are safe. They are all across", "Everyone who left here is long dead", "Shall I keep the light with thee a while?")
    if n == 1 then
      say "\"Are they?\" he says. \"All of them?\" He counts something on his fingers. \"The little one, too? She had a cough.\""
      say "And he holds up the lamp, a last time, and gives it one long; and, a long way off, as if there were nothing strange in it, the {MARK} does the same."
      sound "bell"
      say "Then there is a ring of stones, and the dew, and it is only dark."
      keep.ending = "answered"
      give("starglass", 1)
    elseif n == 2 then
      say "He thinks about it. One can see that he has thought about it before. \"Then who lit that one?\" he says; and thou hast no answer to that which is any use to him."
      say "He turns down the wick, a little at a time, as people do who were taught not to waste it."
      keep.ending = "out"
      karma(-80)
    else
      say "\"If thou hast nowhere to be,\" he says. He shows thee how it goes. Three short: here is the shore. One long: come home. It is harder on the arm than it looks."
      say "Toward morning he gives thee the lamp to hold, and does not take it back until he has asked if thou art tired."
      keep.ending = "kept"
      give("oil", 3)
    end
    camera()
    stage(3)
    journal "Thou hast spoken with the keeper of the other light. Tell {REEVE} of {TOWN}."
    mark("{REEVE}", reeve:spot())
  end)
end

every(1, function()
  if stage() == 1 and near(FAR, 7) then
    if not night() then
      if keep.late then return end
      keep.late = true
      scene(function()
        say "There is a ring of old stones here, and grass, and a view of the {MARK}, very small and exact. There is nobody. The grass in the middle of the ring is worn quite flat."
        if choose("Wait here for the dark", "Come back by night") == 1 then
          fade(1)
          till(22)
          fade(0)
        end
      end)
      return
    end
    stage(2)
    keep.held = 0
    foes("{DARK}", 4, FAR, "what the light keeps off")
    tell "There is a light, among old stones; and round it, just where it stops, things are walking up and down."
    journal "Something in the dark does not want the other light to be answered. Get through to it."
  elseif stage() == 1 then
    keep.late = nil
  elseif stage() == 2 and foes_left() == 0 and near(FAR, 6) then
    if keep.met then return end
    keep.met = true
    keeper()
  end
end)
