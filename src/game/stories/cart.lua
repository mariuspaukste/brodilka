-- The cart that did not come, and what was in it.
local reeve = person "{REEVE}"
local WRECK, HIDE = {WRECK}, {HIDE}

reeve:topic(function()
  if done() then return end
  if begun() then return "The cart from {OTHER}" end
  if done "{T1}" and day() > (kept("{T1}", "day") or 0) then return "Thou art watching the road" end
end, function()
  if stage() == 4 then
    say "The reeve looks at the crate, and at thee, and goes quite red."
    say "\"It is a bell,\" says {REEVE}. \"It was to be a surprise. A town ought to have one. One can be a great many houses and still not be a town, and then somebody hangs up a bell.\""
    if keep.opened then
      say "\"But thou knowest that,\" the reeve adds, looking at the nails."
    end
    local n = choose("Who paid for it?", "Let us hear it")
    if n == 1 then
      say "\"Nobody,\" says {REEVE}, which is an odd sort of name. \"I had some put by. What was I going to do with it, buy a second hat?\""
    end
    take "a crate, nailed shut"
    scene(function()
      fade(1, 1)
      say "It takes six people, two ropes and a good deal of advice."
      fade(0, 1)
      camera({SQUARE})
      sound "bell"
      wait(2)
      say "Everyone in {TOWN} stops, with whatever it is in their hands. It is not a very good bell. It has a flat place in its voice, like a man who has been told a joke at a funeral."
      sound "bell"
      say "By evening nobody can remember the place without it."
      camera()
      give("gold", keep.carter and 200 or 120) give("{GIFT}", 2)
      fame(80) karma(keep.carter and 250 or 50)
      _fortune({SLOT}, 2)
      keep.day = day()
      if keep.carter then
        finish "{TOWN} has a bell, and {CARTER}, who saved it, has a stick, and a chair by whichever fire he likes."
      else
        finish "{TOWN} has a bell. It was rung first for {CARTER}, who brought it as far as he could."
      end
    end)
    return
  end
  if begun() then
    say "\"By the {OTHER} road. It is a blue cart, and {CARTER} sings. If thou canst not hear him, that is what I am afraid of.\""
    return
  end
  say "\"There is a cart,\" says {REEVE}. \"There ought to be a cart. {CARTER} left {OTHER} five days ago, and it is a two days' road, and he is never late, because he cannot bear to miss supper.\""
  local n = choose("I will find him", "What was he carrying?")
  if n == 2 then
    say "\"Oh, things,\" says {REEVE}. \"Nails. Never mind what he was carrying. It is of no importance at all.\" It is the worst lie that thou hast been told this year."
    if choose("I will find him", "Then he can keep them") == 2 then
      say "\"It is him that I want,\" the reeve says. \"The rest is only... it is only nails.\""
      return
    end
  end
  stage(1)
  build("Cart", WRECK)
  journal "A blue cart is three days late for {TOWN}, with {CARTER} on it. Look for it along the road to {OTHER}."
  mark("the {OTHER} road", WRECK)
  say "\"Listen for the singing,\" says {REEVE}."
end)

on.reach(WRECK, 5, function()
  if stage() ~= 1 then return end
  scene(function()
    camera(WRECK)
    say "It is blue, where it is not splinters. One wheel is still going round, very slowly, whenever the wind thinks of it."
    say "There is no carter; there is no blood, or not much. The beasts have been cut loose, all of them, with a knife. Somebody had time for that, and used it on the horses."
    say "Something heavy has been dragged off the tail of the cart, into the rough. It goes a little way, and rests, and goes a little way."
    sound "growl"
    say "And thou art not the only one to have found the trail."
    camera()
    stage(2)
    foes("{BEAST}", 4, HIDE, "the beasts")
    journal "{CARTER} cut his animals loose and dragged something away from the wreck. Beasts are on the same trail. Follow it."
    mark("the trail", HIDE)
  end)
end)

local function found()
  if stage() ~= 2 or foes_left() > 0 or not near(HIDE, 6) then return end
  stage(3)
  scene(function()
    camera(HIDE)
    say "Someone is singing. It is not good singing, and it has been going on for a long time."
    say "He is under the bank, with his back against a crate, and his leg goes a way that legs do not. \"That thou, supper?\" says {CARTER}."
    local n
    if has "bandage" then
      n = choose("Splint the leg", "Take the crate first, it is what they want", "What is in the crate?")
    else
      n = choose("Carry him to the road", "Take the crate first, it is what they want", "What is in the crate?")
    end
    if n == 3 then
      say "\"Nails,\" says {CARTER}, and laughs till it hurts him, which is not long. \"Look, if thou must. I would. I have had nobody to look at but {BEASTS}.\""
      say "It is a bell, no bigger than a bucket, in a great deal of straw. {TOWN} is written round it, by somebody who had to squeeze in the last letters."
      keep.opened = true
      n = choose("Take him, and come back for it", "Take the bell. He can wait") == 1 and 1 or 2
    end
    give "a crate, nailed shut"
    if n == 1 then
      take "bandage"
      say "He weighs about as much as a cart. He sings the whole way to the road, and there, thanks be, is somebody with a mule. Then thou goest back for the crate, and it is heavier than he was."
      keep.carter = true
      journal "{CARTER} is on his way to {TOWN} on a mule, singing. Bring the reeve the crate."
    else
      say "\"Aye,\" he says. \"That is right. That is the job.\" And, when thou art some way off, he begins to sing again; and thou canst hear exactly where it stops."
      karma(-150)
      journal "Thou hast the crate. By the time that anyone came for {CARTER}, there was no more singing. Bring the crate to {REEVE}."
    end
    camera()
    stage(4)
    mark("{REEVE}", reeve:spot())
  end)
end
on.slain(found)
on.reach(HIDE, 5, found)
every(3, function()
  -- (beasts that another hand has slain, or that have wandered off)
  if stage() == 2 then found() end
end)
