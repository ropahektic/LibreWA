# Questions about the specs

Nothing listed here is patched around in the code. All cases of 1a, 1b, 1c, 1e and 2a are exact.
Of the whole turns (1g), 89 of 106 are. The others need columns of the next export: see 64, 65, 67 and
68 under "Answered".

## Open

7. **Aiming with up and down** is specified for the rope (04) and the bazooka (06). With any other
   weapon the keys only reset the idle count.
8. **A landing that ends in the same frame the character starts to move** (03, "Clocks" and step 9):
   it stands and then falls at once. Does that `falling` row still show the finished clock? The code
   shows `other` 0. No recorded run shows it.

Milestone 2. The code does what is written here until it is answered:

59. **The water step on the rope**: the main point is answered (02, "Water"; 04, "The physics pass on the
    rope"; 08, "Drowning", step 1): the water test comes first, and a skim lets the rope go. Not
    recorded is whether the pass with a water step swings or makes the plain move. The code does the
    plain move of 02, with its contacts, and the angle rolls on.

71. **Selecting the rope in standing_alt** with an aim below the floor. 03, "Weapon select", keeps the aim in
    every state but aiming and standing. But the select also makes standing_alt aim, and 04, "Aiming on
    the ground", brings the aim into range on entering aiming from standing_b. Which one holds? No case
    shows it. The code follows 04 here, so the aim is raised.
72. **Two selects in one frame**: if a row has both `in_select` and `in_select_late`, the next row's `weapon`
    names the late one. Which weapon did the first select choose? The same holds for an `in_select` of 2.
    The code takes the weapon of the next row.
73. **The proposed keys for `other` weapons** (05) leave these rows open:
    - t081 and t082: `firing` is followed by `standing`, which 05 takes for an `o<j>_after_shot` of 0. But in
      both the turn ends in that same frame (`in_turn_end` 1 on rows 5855 and 9501). Does the end of the
      turn make the character stand instead?
    - In t081 and t082 the power stays 0 through the shot. Which `o<j>_power_step` says that: 0?
    - In t099 `shot_done` goes back to `firing` without a new press. Is that the rule for all further
      shots of `o<j>_shots`?
    - In t099 the aim also moves in firing, after_shot and shot_done (rows 36104 to 36110, down held).
      `o<j>_aim_moves` speaks of aiming only.

74. **A slider that meets land and somebody at the same step**: a plain knock works, but not this. Floor from
    row 177, and from row 176 at columns 194 and up. A slider from (188.0, 170.99998) with vx 200000
    comes to the edge of one row. Somebody stands on the higher ground at (200.0, 169.99998). In the next
    test position both the edge and that character block. By 08, "Land first", the contact is with the
    land. The step over the edge (02) is then blocked by the character, as 08 has every outline test see
    it. So the slider is thrown back with vx -110587, and the other one is not touched. Message
    2026-12-16-08 says a slider is never stopped by somebody who stands. Is it a knock here too? If so,
    does the character come before the land, or is it met by the step over the edge?
75. **Which outline tests see the character that was just hit?** By message 2026-12-16-08 a jumper bounces off
    somebody beside it, so the test for ground one row lower (02, left or right face) leaves that
    character out in the code, though 08 says that every outline test sees solid characters. Not
    said, and left as 02 has it with the character seen as land:
    - a falling character with the same side contact lands on the other one's shoulder;
    - a jumper that touches the shoulder with its bottom face (6 rows higher at 8 columns, 10 at 7, 13 at
      6) lands there;
    - a jumper that rises and touches with its top face, 5 to 8 rows lower, stops with both speeds 0.

A case with `aim_fold_rule` on is refused, because 04 does not cover it.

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
54. **Walking up somebody's outline**: 08, "Every outline test sees solid characters" and "Walking over a
    character", and 03, "The ground probe". A walker climbs over a character as over land. Eight recorded
    stops are not explained yet and will become cases.
55. **When a grave has its behaviour step**: 08, "The grave's movement", "Its behaviour step": right after
    its own team. The frame of its removal counts as active. For the teams see 60.
56. **A grave's place in the list**: 08, "The grave's movement", "Its place in the body list". The code reads
    `g<k>_list_index` if a case has it, and counts the bodies it knows of if not.
57. **More about the weapon used in a jump**: 08, "The jump and landing after a weapon used in the air". It
    needs `weapons_on`, and `weapon_in_use` stays 0.
58. **The worked example of the grave's movement**: 08, corrected there. The contact at y = 41578961 is
    the second.
60. **Who is in which team**: 05, "New header keys", `c<k>_team`, and 08, "Its behaviour step". A grave has
    the team of the character whose death made it. The cases do not carry the key yet; without it the
    code takes all characters for one team.
61. **The place of a weapon select among the events**: 03, "Input events". A select that is input comes
    first, before the held keys and every other event. Corrected by message 2026-12-16-06: the late ones
    are not input but made by the turn logic after the step (03, "Late selects"). `in_select` counts them
    too until the next export, and the code does not try to tell them apart.
62. **The idle count after a select in `rope_shot`**: 03, "Weapon select". It stays 0, as step 3 does not
    count while `weapon_in_use` is 1. In the frame in which the rope takes hold it goes to 1, as at
    every attach.
63. **A select while weapons are not enabled**: 03, "Weapon select". Not known, as every recorded select has
    `weapons_on` 1. It raises the weapon until a case shows otherwise.
64. **Aiming `other` weapons** and 65. **firing them**: 05, "Proposed: how an `other` weapon is aimed and
    used". The code reads the keys `o<j>_...` and the column `other_kind`, but no rule uses them yet. Until
    the next export these runs differ: t004, t005, t013, t014, t016, t030, t039, t051, t060, t076, t081,
    t082, t096, t099. For what the proposal leaves open see 73.
66. **The rope's aim floor at a select**: 03, "Weapon select", the aim. Only in aiming and standing; all
    other states keep the aim. For standing_alt see 71.
67. **A select in the frame in which a shot from the air attaches**: 03, "Late selects" and "What a late
    select does". The two (t024 frame 36386, t094 frame 21933) are late ones, and do nothing in their
    frame. They differ until the next export puts them in `in_select_late`.
68. **An idle count that starts again by itself**: 03, step 3, "Idle restart". The code follows
    `in_idle_restart`. t009 (frame 15281) differs until the next export has that column.
69. **A hard-landing mark that goes away early**: 03, step 8, getting_up. It is cleared once the clock is at
    44136 or more. Recorded once.
70. **A turn that ends on the rope**: 04, "Contacts end the turn's rope". It depends on `turn_end_hold` and
    on moving.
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
