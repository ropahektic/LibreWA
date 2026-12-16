# Questions about the specs

Nothing listed here is patched around in the code. All cases of 1a, 1b, 1c, 1e and 2a are exact.

## Open

7. **Aiming with up and down** is specified for the rope (04) and the bazooka (06). With any other
   weapon the keys only reset the idle count.
8. **A landing that ends in the same frame the character starts to move** (03, "Clocks" and step 9):
   it stands and then falls at once. Does that `falling` row still show the finished clock? The code
   shows `other` 0. No recorded run shows it.

Milestone 2. The code does what is written here until it is answered:

54. **Walking up somebody's outline**: 08 says that a solid character stops a walker as a wall does, since
    it cannot climb 16 rows in steps of 8, and that walkers never came closer than 8 columns. But
    the outline is round. With the probe of 03 a walker on level ground finds a free place 6 rows up at 8
    columns, then 4 more rows up at 7, and so on over the head. The code follows 08: if the place
    beside, or the first one above land there, is taken by a character, the step is blocked. Walking
    along and down from a head works by the probe of 03. What happened at exactly 8 columns (243 frames):
    had the walker gone up?
55. **When a grave has its behaviour step** (08, "Water"): 06, "The body list" names only projectiles and
    characters. The code lets graves act after all characters. It matters in the frame in which a
    grave gets into the water: a blast of that frame still moves it. The frame in which it is removed
    does not set the activity count. And a grave that a blast has thrown out of the water gets
    gravity there, but meets no land any more.
56. **A grave's place in the list**: no column gives it, and it decides in which frame a resting grave
    notices that its land is gone. The code counts the bodies it knows of, so in a run with unknown
    bodies the `g<k>_` columns can be up to 12 frames off after that.
57. **More about the weapon used in a jump**: does it need `weapons_on`? The code does not ask for it, as 08
    does not. Does it change `weapon_in_use`? The code leaves that alone. A run that begins on the row of the
    fire key cannot be exact, as only the row before names the weapon.
58. **The worked example of the grave's movement** (08) calls the contact at y = 41578961 the first. By the
    rules there is one before it, 24 frames earlier, with vy 293584 at the start of the frame and -185584
    after it. With that one everything in the example is exact, the 89 frames too.
59. **Getting into the water on the rope without a skim**: 02, "Water" gives such a character the plain
    water step, and "the move then runs". 04, "The physics pass on the rope" puts the swing in the place
    of the move while the rope is attached. Which one runs in that single frame, before the behaviour
    step lets the rope go? And does the angle roll on, or follow the rope? The code does the plain
    move of 02, with its contacts, and the angle rolls on.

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
50. **The skim factor of a character**: 02, "Water" ("The skim", "Measured", the worked example). It is
    the same constant for everybody, 131072. For the rope without a skim see 59.
51. **A drowning character above the water line**: 08, "Drowning", step 3, and 02, "Water", "Which
    step". The water step goes on there.
52. **The rolling angle while drowning**: 08, "Columns while drowning", and 02, "The rolling angle". It
    goes on turning in every pass.
53. **Cases without `c<k>_water_damping`**: 05, "New header keys", and 08, "The water damping d". Later
    cases will carry the key. Without it the code takes 52428.
34. **Several characters thrown by one blast**: 08, "The body list order", "One blast, several characters".
35. **Places the case does not show**: 08, the paragraph of that name, and 05, "When `list_index` is
    taken". The place is taken from the row. For graves see 56.
36. **Standing on somebody's head**: 08, "Every outline test sees solid characters".
37. **Walking and reeling**: the same place in 08. Both see solid characters; for walking see 54.
38. **A knock or a head-butt as a contact**: 08, "What every character contact shares with a land
    contact" and "Counting". It does not count toward the two contacts of a frame.
39. **Land and a character at the same step**: 08, "Land first".
40. **`blown_b`**: corrected by message 2026-12-16-03. A water skim sets it, and its rules are those of
    blown: 03 (the state table, steps 8 and 9), 05 ("New state words"), 02 ("Sliding, tumbling and
    blown") and 08 (the group table).
41. **The fall-hurt value of a character thrown from standing**: 08, "The fall-hurt value after a standing
    start".
42. **Using a weapon in a jump**: 08, "The jump and landing after a weapon used in the air". The word is
    `jump_weapon`. For what is left see 57.
43. **Drowning**: 08, "Drowning". The character sinks for many frames and is removed at the kill line.
44. **When activity is looked at**: 08, "Settling".
45. **The start of dying**: 08, "Dying and the death blast", "Rows of a death". It is in the character's own
    behaviour step.
46. **What else goes on in a dying character**: 08, "Anything else in a dying character".
47. **The grave's shape and fall**: 08, "The grave" and "The grave's movement". For what is left see 55,
    56 and 58.
48. **Several things set off by one blast**: 08, "Rules with no recorded case", last item.
49. **Wind that changes during a run**: the extra column `wind` after `blast`, which `loam replay --rows`
    adds, is right. `step` and `free` go by it. The wind stays fixed in sessions that are compared.
