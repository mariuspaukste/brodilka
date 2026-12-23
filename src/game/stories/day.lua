-- What a town does for somebody, when it has got into the way of it.
local reeve, a, b = person "{REEVE}", person "{A}", person "{B}"
local SQUARE = {SQUARE}

reeve:topic(function()
  if done() then
    return day() > (keep.day or 0) and not keep.drink and "How goes {TOWN}?" or nil
  end
  if done "{T4}" and day() > (kept("{T4}", "day") or 0) then return "Why is everyone whispering?" end
end, function()
  if done() then
    say "\"It goes,\" says {REEVE}. \"It goes on. That is the thing about it, I keep looking round for somebody to thank.\" There is a jug under the counter, and two cups, and it is plain that the second has been waiting."
    keep.drink = true
    give("{GIFT}", 1)
    return
  end
  say "\"Nobody is whispering,\" whispers {REEVE}. \"Come out into the square. Not yet. Now. Try to look as if thou hadst not been told.\""
  scene(function()
    fade(1, 1)
    a:go(spot(SQUARE.x - 1, SQUARE.y + 3)) b:go(spot(SQUARE.x + 1, SQUARE.y + 3))
    wait(1)
    fade(0, 1)
    camera(SQUARE)
    sound "bell"
    say "They are all there. There are tables, no two of a height, and things on them that people have been hiding from one another for a week."
    if kept("{T2}", "carter") then
      say "{CARTER} is singing, with his stick across his knees. Nobody has asked him to. Nobody, this once, asks him to stop."
    end
    if kept("{T1}", "ending") == "paid" then
      say "At the end of the longest table there are five big men with clean hands, who have brought their own spades, in case."
    end
    if kept("{T3}", "ending") == "bench" then
      a:say "Move up, {B}. No, further. There."
      say "Under the pear tree there are two small people on a stone bench, sharing something that they were certainly told not to touch."
    elseif kept("{T3}", "ending") == "ground" then
      a:say "It moved again last night, thou knowest."
      b:say "I know. I helped."
    else
      say "There is one place laid that nobody sits in. {REEVE} looks at it, now and then, and away."
    end
    reeve:say "I am to make a speech. I have been told how long it may be."
    say "\"When I came here,\" says {REEVE}, \"there was a stake in the ground, with a rag on it. I thought: well, it is not much. And somebody said to me that nothing is, the first day.\""
    say "\"That is all,\" says {REEVE}. \"There was more. I find that I do not need it.\""
    local n = choose("To {TOWN}!", "To whoever put in the stake", "Say nothing, and eat")
    if n == 1 then
      say "They make so much noise that the {MARK} rings with it."
    elseif n == 2 then
      say "It is drunk very quietly, and everyone is careful not to look at thee at all."
    else
      say "Somebody puts more on thy plate. Somebody else does the same, from the other side. It appears to have been arranged."
    end
    if night() == false then till(21) end
    say "It goes on until the stars are out. Somebody has carved a name on the step of the {MARKET}, not very straight. It is thine."
    camera()
    a:back() b:back()
    give("gold", 300) give("{PRIZE}", 1) give("{GIFT}", 5)
    fame(200) karma(200)
    _fortune({SLOT}, 2)
    keep.day = day()
    finish "{TOWN} has a day of its own in the calendar now. It is the day that thou didst come."
  end)
end)
