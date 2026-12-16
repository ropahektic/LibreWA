# Questions about the specs

Nothing listed here is patched around in the code. All cases of 1a, 1b, 1c, 1e and 2a are exact.

## Open

7. **Aiming with up and down** is specified for the rope (04) and the bazooka (06). With any other
   weapon the keys only reset the idle count.
8. **A landing that ends in the same frame the character starts to move** (03, "Clocks" and step 9):
   it stands and then falls at once. Does that `falling` row still show the finished clock? The code
   shows `other` 0. No recorded run shows it.

Milestone 2. The code does what is written here until it is answered:

34. **Several characters thrown by one blast** (08, "Moving to the end"): in which order do they go
    to the end of the list? The code goes by character number, as for behaviour steps.
35. **Places in cases**: no column tells the projectile's place, or those of bodies outside the run. The
    program remembers from its own frame before which characters went behind the projectile. A
    character that moves to the end gets one more than the highest place it knows of. Only the resting
    skip of a character that was given a speed of 0 could tell the difference.

36. **Standing on somebody's head** (08, "Any other moving character"): the spec says that a falling
    character lands there. For it to stay there, the other tests of the physics pass (02, steps 3 and 7,
    "land needs support", the step over an edge) have to see solid characters too. The code does it like that.
    Swinging on the rope sees them as well; the rope itself only bends round land.
37. **Walking, and reeling in or out,** only look at land: a walker passes through others.
38. **A knock or a head-butt as a contact**: the code lets it count as one of the two contacts of a
    frame, puts the mover at the place of contact (from which dx and dy are taken), and lets it cancel a
    flying rope shot and the "rope attached" mark, as contacts with land do.
39. **Land and a character, or two characters, at the same step of a sweep**: land comes first, then
    characters by their place in the list.
40. **`blown_b`** is not described in 03 and has no word in 05. The code does not know it.
41. **The fall-hurt value of a character thrown from standing** (08, "Fall damage"): standing sets it to
    0, and neither a blast nor a knock is said to change it. So the first contact of a character that was blown or
    knocked over from standing does not hurt, however hard it is. Only once it slides does the
    value come back (03, step 6). Is that right?
42. **Using a weapon in a jump** (08, "The jump and landing after a weapon"): which `weapon` word will it have? The
    code runs both clocks but starts `jump_after_fire` for no weapon, so only a run that begins inside
    such a jump can be exact.
44. **When activity is looked at** (08, "Settling"): the code takes the state a character has at the
    end of its behaviour step. A projectile also counts in the frame in which it goes off or sinks.

45. **The start of dying**: the code lets `in_die` act at the very end of its frame, like `in_turn_end`.
    The next 86 rows show `dying`, and the row after them the blast and `present` 0. A run cannot begin
    while a character is dying, as no column says for how long it has been.
46. **What else goes on in a dying character**: the idle count goes on if it has the turn (03, step 3),
    and so do its facing keys. The spec only speaks of physics and blasts.
47. **The grave's shape and fall** are stand-ins: it has the character's outline, falls with gravity,
    stops dead at its first contact, and stays until the land under it is gone. It is not pushed by blasts, and
    it is removed at the kill line. From the first hole it makes that takes about 30 frames, not the 89 that
    08 tells of, so deaths on the page follow each other sooner than they should. Cases do not depend
    on it, as `in_die` says when the next death begins. The columns `g<k>_*` are not read.
48. **Both at once**: if one blast sets off several things in a frame (two projectiles, two deaths), each
    sees what the one before has left, in list order for projectiles and by number for characters.

50. **The skim factor of a character** (02, "Water"): its value is not given, and 05 has no header key
    for it. The rule is in the code, but every character has the factor 0, so nobody skips.
51. **A drowning character above the water line**: a blast can throw a character upward just before its
    first water step, and it can then come out of the water while drowning. 02, step 3 would give it
    gravity there. 08, "Drowning", step 3 has the water step in every frame, and the code does that.
52. **The rolling angle while drowning**: 02, "The rolling angle" turns it in every pass and state. 08,
    "Columns while drowning" carries everything but place and speed unchanged. The code follows 08:
    the angle turns in the frame of entry and then stays.
53. **Cases without `c<k>_water_damping`**: none of the cases here has the key. The code then takes
    52428, a stand-in just outside the recorded range, so a run that gets into the water needs the key.

A case with `aim_fold_rule` on, or with `turn_end_hold` 1 to 3, is refused, because 04 does not cover
these values.

## Answered

1. **How `angle` changes in flight**: 02, "The rolling angle".
2. **The clock on the first standing row after a recovery**: 03, "Clocks"; a leftover without effect.
3. **`land_chute`**: the short landing's step. The two `..._after_fire` kinds came with 08.
4. **Which weapons an idle character raises**: those with `weapon_raised` = 1. A weapon use in
   progress (`weapon_in_use`) stops the idle count.
6. **A drop first, then a wall 1 px on**: the step counts as moved, on the spot.
9. **Where ascent damping acts**: near the top of the circle, as the formula in 04 says.
10. **The fall-hurt value on losing the turn**: the settings' value.
11. **The fall-hurt value beside the map**: 0.
12. **Pause and turn end** act at the very end of the frame that `in_pause` or `in_turn_end` marks.
13. **Reeling in past a wrap and out again**: the mark stays and counts again.
14. **Up and down while a shot flies**: ignored, like left and right.
28. **Runs that begin in `firing`**: there are none.
30. **Columns of several characters**: `c0_`, `c1_`, ... (05, "Order and names").
15. **The rolling angle on the rope**: not added.
16. **The fire event under the input lock**: it acts.
17. **Rope columns** and 18. **header values**: 05, "Rope runs".
19. **The rope columns without a rope**: anchor, length and link count are 0.
20. **The shot columns after a shot** keep their last values, and `push` keeps its value after a
    let-go. A shot that attaches or misses has grown in that frame; one lost to a contact has not.
32. **`p_mid_x`, `p_mid_y` on the row where the projectile first appears**: 0.
21. to 27. and 31. **The shot states**: 06, "More rules for the shot states" and step 5 of "Charging
    and firing".
33. **The frame in which the bazooka's fire key goes down**: `weapon_in_use` becomes 1 at once (06),
    so the idle count stays 0, and up or down already moves the aim.
29. **The shot's end and dying**: 08. `after_shot` and `idle_d` last one row each; only a projectile in
    the water could reach a drowning character.
5. **Water for characters**: 02, "Water"; the damping is a header value (05). For the skim see 50.
43. **Drowning**: 08, "Drowning". The character sinks for many frames and is removed at the kill line.
49. **Wind that changes during a run**: the extra column `wind` after `blast`, which `loam replay --rows`
    adds, is right. `step` and `free` go by it. The wind stays fixed in sessions that are compared.
