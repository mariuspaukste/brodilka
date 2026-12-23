-- The toll on the road: robbers who were not always robbers.
local reeve = person "{REEVE}"
local CAMP = {CAMP}

reeve:topic(function()
  if done() then return end
  return begun() and "The men on the road" or "Is anything the matter?"
end, function()
  if stage() == 3 then
    say "\"Paid?\" says {REEVE}. \"Paid for what?\" Then there is a silence, and an old account-book is taken down, and a page is found, and looked at for some time."
    say "\"They cut the road to {OTHER}. Eleven weeks. I told them, at harvest.\" The book is shut. \"There have been two harvests.\""
    local n = choose("Then pay them now", "Give me the purse. I will take it", "They are robbers still")
    if n == 3 then
      say "\"So they are,\" says {REEVE}, very relieved. \"So they are. Thou wilt see to it?\""
      stage(4)
      journal "The reeve of {TOWN} would rather have the men on the road driven off than paid. They are in their camp on the way to {OTHER}."
    else
      say "It is a heavy purse, and the reeve holds on to it a moment longer than is polite."
      keep.purse = true
      give "the road-menders' wages"
      stage(5)
      journal "Take the road-menders' wages to their camp on the way to {OTHER}. Nobody has counted them but thee."
    end
    mark("the camp", CAMP)
    return
  end
  if stage() == 6 then
    if keep.ending == "slain" then
      say "\"All of them?\" The reeve sits down. \"Well. The carts will run.\" There is a page in the account-book that is torn out, quite small, and burnt."
      give("gold", 160) fame(60)
      _fortune({SLOT}, 1)
      finish "The road from {TOWN} to {OTHER} is clear. There were five men on it who had cut it with their own hands."
    elseif keep.ending == "paid" then
      say "\"They have mended the ford,\" says {REEVE}. \"Nobody asked them. They have put up a rail.\" A pause. \"I sent them bread. It seemed the least. It was the least, I looked it up.\""
      give("gold", 140) give("{GIFT}", 2) fame(80) karma(250)
      _fortune({SLOT}, 2)
      finish "The men who cut the road to {OTHER} have been paid for it, two harvests late, and keep it now better than any watch."
    else
      say "\"Gone,\" says {REEVE}, \"and the wages with them? I never had such luck with a debt.\" It is said very kindly, and looked at thee over."
      give("gold", 60)
      finish "The road-menders of {TOWN} went away unpaid. Someone knows who has their wages."
    end
    keep.day = day()
    unmark()
    return
  end
  if begun() then
    say "\"Half a day out, on the {OTHER} road. Follow the smoke. They are not even ashamed of it.\""
    return
  end
  say "\"Thou hast come at the right time,\" says {REEVE}, \"which is to say a bad one. There are men on the road to {OTHER}. They stop every cart, and take one thing in ten. One in ten! They keep a tally. I never heard of robbers with a tally.\""
  if choose("I will go and look at them", "One in ten is less than a tax") == 1 then
    stage(1)
    build("Camp fire", CAMP)
    journal "Men have made a camp on the road from {TOWN} to {OTHER}, and take one thing in ten from every cart. Go and see what they are."
    mark("the camp", CAMP)
    say "\"Look at them as hard as thou likest,\" says the reeve."
  else
    say "\"That is what frightens me,\" says {REEVE}. \"They may have noticed.\""
  end
end)

local function fight()
  stage(4)
  foes("{ROBBER}", 4, CAMP, "road-menders")
  foes("{CHIEF}", 1, CAMP, "their foreman")
  journal "It has come to blows at the camp on the {OTHER} road."
end

on.reach(CAMP, 5, function()
  if stage() == 1 then
    scene(function()
      camera(CAMP)
      say "There is a fire, with a pot on it, and the pot has been scrubbed. The spades are stacked, blades in, under a cloth. It is the tidiest den of thieves that thou hast ever seen."
      say "A big man gets up from a stone, wiping his hands. \"One in ten,\" he says. \"Or turn about. We are not animals.\""
      local n = choose("I have come to drive you off", "Whose spades are those?", "What do you want it for?")
      if n == 1 then
        say "\"Have you,\" says the big man. He sounds more tired than angry. \"Well. Get up, lads.\""
        camera()
        fight()
        return
      end
      say "\"Ours,\" he says. \"What does one cut a road with? Eleven weeks, from the last house in {TOWN} to that hill. At harvest, we were told. We are still being told.\""
      say "He shows thee the tally. It has a number at the top, and it is going down. \"When it comes to nothing,\" he says, \"we shall go home. Not a day after. We shook hands on it.\""
      camera()
      stage(3)
      journal "The robbers on the {OTHER} road are the men who cut it, and were never paid. Have it out with {REEVE}."
      mark("{REEVE}", reeve:spot())
    end)
  elseif stage() == 4 and foes_left() == 0 then
    fight()
  elseif stage() == 5 then
    scene(function()
      say "They all look at the purse, and then, with some care, at something else."
      local n = choose("Your wages. Count them", "The reeve would not pay (keep it)")
      take "the road-menders' wages"
      if n == 1 then
        say "The big man counts it. He counts it twice, and gives thee back a coin. \"One over,\" he says. Then he takes the tally, and puts it on the fire, and they stand and watch it burn as though it were a good play."
        keep.ending = "paid"
      else
        say "\"No,\" says the big man. \"No, I did not think so.\" They are packed before the pot is cold. He stops by thee. \"It was good of you to try,\" he says; and that is the worst of it."
        give("gold", 220) karma(-300)
        keep.ending = "cheated"
      end
      clear(CAMP)
      stage(6)
      journal "The camp on the {OTHER} road is empty. Tell {REEVE}."
      mark("{REEVE}", reeve:spot())
    end)
  end
end)

on.slain(function()
  if stage() == 4 and foes_left() == 0 then
    keep.ending = "slain"
    karma(-60)
    clear(CAMP)
    stage(6)
    journal "It is quiet at the camp. In the big man's coat there is a tally, and it had only a little way to go. Tell {REEVE}."
    mark("{REEVE}", reeve:spot())
  end
end)
