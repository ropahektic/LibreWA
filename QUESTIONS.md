# Questions about the specs

Nothing listed here is patched around in the code. All cases of 1a, 1b, 1c, 1e, 1g, 2a, 2b-settle and
4a-bouncer are exact. Those of 4b-twin-gun are exact but for y003 (143). Those of 3a-flow are not
(121 to 133, 145, 146 and 159 to 161). Those of 4c-arrow and 4d-tools neither (162, 163, 139 and 140b).

## Open

8. **A landing that ends in the same frame the character starts to move** (03, "Clocks" and step 9):
   it stands and then falls at once. Does that `falling` row still show the finished clock? The code
   shows `other` 0. No recorded run shows it.

Milestone 2. The code does what is written here until it is answered:

59. **The water step on the rope**: the main point is answered (02, "Water"; 04, "The physics pass on the
    rope"; 08, "Drowning", step 1): the water test comes first, and a skim lets the rope go. Not
    recorded is whether the pass with a water step swings or makes the plain move. The code does the
    plain move of 02, with its contacts, and the angle rolls on.

The turn (09). What 09 itself calls open or not recorded is in `src/unrecorded.rs`, with what the code does
meanwhile. The questions from here on come from the 51 whole turns of 3a-flow. Rows count from 0.

Where the specs and the runs disagree. The code follows the specs:

121. **The player's own selects**: settled for the 186 first selects that `in_select_team` now names. The other 20 come
     with the pick of another character by key: see 127.
123. **Late selects**: at the turn start they show for the whole team, not only for the player (f002 row 219: c4 to
     c7). Inside a running turn there are 35 rows with one. In 14 a tool has just been used that does not end the
     turn, and the hand then has the launcher (f005 row 1801). In the other 21 the player is on the rope and keeps it
     (f006 row 802). What is the rule for these?
124. **Descriptions that do not fit**: (a) charged is 0, but the weapon charges with 873 a frame: f018 (c4, row 1631) and
     f046 (`o2`, c7, row 2550). (b) `in_air` is 0, but the weapon is used in a jump: f004 (row 1660), f013 (826), f029
     (`o5`, c0, 2005) and f050 (2136). (c) f015 `o0_after_shot` is -1 (unknown), but c0 uses it and has one row of
     `after_shot` (1274). The code has none, as 05 says for -1.
125. **The next player of f035**: team 3 has `t3_last_char` -1, and c4 is its first character, with health 100. The run
     has c5. In the other 50 runs the code has the right player.
145. **The bar of a team that is out**: f051 row 408, where a drowning has left team 2 with nobody: `bar_order` goes from
     `3/1,4/2` to `3/1,4`. 09 gives such a team the count 0 but does not say that it leaves the list. The code keeps it.
146. **The last rope**: f044 row 445. Team 3 has one rope (`t3_ammo_rope` 1), and c3 has the weapon `none` from the row on in
     which the rope catches. The code keeps `rope`. The 18 other catches in 3a-flow keep it as well, and none of them is
     the last of its team by the count at the start. Is the hand empty once the last one is used, for other weapons too?

No rule yet. The code does what is written here:

126. **The `other` weapons and the turn**: 10 lists the named weapons; an `other` one still has no rule. The checker
     says so where it matters (f015 row 1274, f026 row 1993); the code lets the turn go on.
127. **Another character of the team goes on with the turn**: the pick of a character. In f005 (row 1802), f016 (1071),
     f020 (1561), f025 (789), f030 (1056), f036 (1096), f037 (597), f042 (218), f045 (1696) and f049 (1653) the hand
     shows the launcher where the code shows `pick`, and a few rows later another character of the team has the turn
     (f005 row 1828: c9, not c7). These rows have no select input. How does the pick choose, and what does the hand show?
     The code keeps the player.
129. **The line of text after a death**: 09, part 4, "The lines of text". A line goes on only in still frames, after the
     display and the swaps: so it is in f001, f004, f006, f007, f008, f012, f018, f026, f030, f032, f047 and f048. Open:
     (a) f023 and f028 have no such wait. As in f012, one character dies, its blast hurts another, and that brings a display
     of 100 frames. In f012 the line comes after it, and in these two the next step does. What makes the difference?
     (b) f051, where a drowning wiped out a team, takes 60 frames more than one line.
     (c) f009: the message of 128 comes 60 frames after the world has settled (row 28 still, `activity` 100 at row 88).
     In f021, f022, f024, f033 and f041 it comes in the first still frame, as the code has it. What is in between?
131. **What keeps the world active after a display without a message**: 09 has 85 frames from the sickness step to the
     turn start. The code keeps the world active for 72 frames after every display.
132. **The panel at row 0**: no start value says whether it is in view. The code takes it as out of view, which fits
     the runs in which nothing else goes on, but not f012: its display comes 22 frames after the first still one, not 20.
133. **Bodies that nobody describes**: in f014, f017, f019, f026 and f027 characters lose 1 point at a time and are pushed
     before the next turn (f027 row 1, c5). Likewise nothing tells what most `other` weapons shoot, and what that does to
     the land and to the characters: the retreat ends differently in f001, f002, f003, f007, f031, f039, f043, f044 and
     f048. When the things in `other_places` go is not known either.
159. **The targets of strikes and seekers**: f018 row 1150, c4 with the seeking shot, has its idle count start again with
     no input or setting in the columns; f041 row 1219, c0 fires the bomb strike, which the code refuses without a
     target. Do the target keys come in the export, as `in_setting` will?
160. **A display two frames late**: f012 shows its display at row 37; the code at row 35 (see 132). The later order of
     dying (row 136) follows from it.
162. **The arrow's two shots** (4c). 10 says `gun_shots_left` counts them. In every 4c row it is 0, also before the
     press, and the code then refuses the press: none of the 13 runs fires. Yet five runs keep the arrow after the shot
     (j003, j006, j007, j009, j012: aiming, weapon `arrow`), as with a shot left, and the eight others put it away.
     Can the column carry the count? With it filled in by hand (2 or 1 before the press, from the weapon after the
     shot; in a copy only), 4 of 13 are exact, and the rest is 163 and 139.
163. **When an arrow's hit shows.** In j002, j003, j005, j006, j007 and j012 the hit character shows the push and
     `blown` already in its `mid_` columns, which 05 and 07 take before every behaviour step. 10 has the hit in the
     arrow's behaviour step (step 5 or 6), which is where the code has it. Does a contact with a character in the
     arrow's physics pass hit it there and then?
161. **A body that throws another when its fuse ends**: f031 row 2034 and f033 row 2729. A body of an `other` weapon lies
     still until its fuse is 0, and in the next frame it flies off with the fuse 8980. The code ends it. Which weapon is
     it, and what is the rule?

Weapons (10). These blocks are built from the spec alone, without cases. The code does what is written here until it
is answered:

137. **Block P, the pieces and the dropped bodies**:
     (a) "The blast's own three draws": a body that moves draws twice in its step and once more for its blast. One that
     lies still draws only once here. Are there three draws for it too?
     (b) A piece has its first behaviour step in the frame after it is made. Or in the same frame?
     (d) A drop in a jump or from the rope: the body is made in the frame of the press, with the power 3276, and the jump
     or the swing goes on.
     (e) The frame of dying in which a number is drawn ("about a quarter"): the code has the 21st.
138. **Block G, the twin gun**: selecting the gun again between the shots loads it with 2 shots. In the corners of the
     doubled box the damage would be below 0; it is 0.
139. **Block A, the arrow**: the 32 outlines and the 32 pictures are missing. The code has a single pixel for both. A
     contact with a character in the physics pass hits that character. The 4c runs show what the pixel misses: in j004,
     j009 and j011 the arrow hits one frame before the code's, from 7.5 px in front of the character (j004 frame 13726).
     `p_turn` gives the index of the outline, but not its shape.
140. **Block T, the tools**:
     (a) The search for a free place for jump-to: only the point itself will do. "Free" looks at land, not at other characters.
     (b) "The landing check of 03 runs there": which rule is that? Here the next physics pass holds the character or lets it
     fall, and a fall ends the use as it ends a shot. The 4d runs (2026-12-18-03) show something else, in all 52: from the
     move on, `rest_counter` is 0 and the character does not move at all until it stands in the 101st frame; the fall
     into the air comes only in the frame after that (u006 rows 74 to 125). The code differs exactly there: 37 runs
     show `rest_counter` 1 on the ground, 12 fall at once. With no physics pass in `jumping_to` all 52 are exact, in
     step and free. Is that the rule? It is not in the code until you say so.
     (e) Every target of 4d stays where it was put down (52 of 52), as the code has it.
     (c) The 19 pictures of the beam. Whoever runs the game has to give them; without them no beam fits.
     (d) Putting down a target counts as a key that ends the start wait. The target stays when another weapon is selected.
141. **Block M, the movement tools**:
     (a) The walk-off point is taken one pixel past the edge, where the walk step of 03 puts the character. The spring rope
     also catches somebody whose very first step leads off the edge, and looks again in the frame after, if the key is
     still held. Only land and water end the drop, not characters or kegs.
     (b) What becomes of the spring rope when the turn ends: it lets go, and the character falls.
     (d) Does the thruster stay in hand after its flight, and does the clock run during it? The code says yes to both.
     (e) "Fall hurt is tracked as there": 02 has nothing on that for other states, so the thruster does nothing.
     (f) Fire in rope_fall with the glider in hand opens the glider and does not shoot the rope.
     (g) A contact never turns the glider's facing, as with a jump.
     (h) The group of the three states in the movement order (08): one of their own.
142. **Block D, traps and kegs**:
     (b) The world waits for a trap that moves or burns, but not for one that lies still. The end of a retreat does not wait
     for any trap.
     (c) "One draw at the end of the fuse" and "none in its other steps": a random fuse (-1) of a map trap is drawn at the
     trigger all the same, as "Traps on the map" says. The drop of a trap draws as that of other bodies does.
     (d) The values of a keg's body: none falls, and no blast moves one. A sinking one keeps 52428 of its speed.
     (e) For a character, a keg is like land: a hard fall onto it hurts.
147. **Block H, the close hits**:
     (a) The uppercut: "when it comes to rest it stands and the use ends", but the table of waits says that its after_shot lasts
     as long as its pictures, and the use ends 70 frames after the take-off. Its fall back takes 50 frames on flat ground, so
     the code shows after_shot for 19 rows once it is still, then shot_done for one. Which is it, and is it 19 elsewhere too?
     (b) The uppercut in the air meets land as a jumper does, but does not land: it bounces as a jumper would, without the
     step over an edge, and is still once both speeds are 0. A roof stops its rise.
     (c) Draws: each character hit draws as for a blast's damage (07). None is drawn at the press or at the hit itself.
     (d) "Moving" is meant as in 00 (a speed, the water, or gravity that pulled). A character at rest on the rope is hit.
     (e) The chop under doubled damage: the code doubles the smaller half, so the character loses all its health.
     (f) The group of the uppercut state in the movement order: one of its own, as for the movement tools.
     (g) The hole of the uppercut: the code cuts a picture that whoever runs the game gives, with its middle at the place
     the spec names. Without one it cuts nothing. The same will do for the cutter and the borer.
148. **Block F, strikes and flames**:
     (a) The use: putting the target down with a strike in hand is the press. The character then goes through firing (one
     row) and after_shot (one row) as with the tools, and the plane sets out in the frame of after_shot. Is that the
     frame "the target is put down" in, or the one before?
     (b) A drop's first behaviour step (fuse, sway) is in the frame after it is made, as for pieces (137 b).
     (c) The world waits for a plane on its way, and for flames whose `moving` is 1.
     (d) A bouncing drop's wall bounce is the bouncer's 60, and the strikes' drops keep the launcher's air keep and
     gravity. "At rest" for the drop that goes off is the resting flag of 06.
     (e) The landing draw of the bouncing drops is the one draw that every bottom contact of a bouncer makes (Block B),
     now with its value used.
     (f) Flames take their step at the end of the physics pass, before the input. A flame touches the first character in
     reach even if it is dying or drowning; such a character takes nothing and makes no cry, but the flame waits.
     (g) A character on the rope that a flame touches lets go, as after a blast (spec: open).
     (h) The cap: a flame that goes out at the end of its step no longer takes up room. So the second of its two children
     puts out the oldest of the others (here the first child).
     (i) A blast reaches flames with its damage times the damage factor, as it reaches characters.
     (j) The cry of pain: one cry of 24 frames ago no longer counts. Do blasts, falls and close hits start that clock too?
     The code starts it only for flames.
     (k) The flames of the fire bottle and the fire strike start at the blast's center, which is the body's place for
     both, as their offset is 0.
     (l) `fire_hit_cost` and `fire_turn_cost` have no standard values. The code has 0 for both.
149. **Block K, the burst guns**:
     (a) The gaps of the small and quick guns: the code has 30 and 6 frames. They follow from the recorded ends (154 and
     58 frames after the first shot) with the waits of 2 from the table, as the rapid gun's 4 and 0 give its 78.
     (b) The shooter stays in firing from the first shot to the last, and the shots left count down as for the twin gun.
     A + j is not kept within the aim range.
     (c) A shot on somebody on the rope makes it let go, as for the twin gun.
     (d) The hole: 07's for D 5 is a radius of 6 pixels, which the code cuts.
150. **Block S, the seekers**:
     (a) `seek_scale` has no standard value. The code has 0, with which nothing pulls; the flying seeker still steers.
     (b) The steering step comes after the whole physics pass, after the speed cap of 02, also in the water and in the
     frame in which the seeker goes off.
     (c) The target is the one put down last, as for the tools (140 d). A press without one fires nothing. A seeker shot
     from the rope seeks too.
     (d) The flying seeker's power is set at the press, as for the lobber, and the shot leaves in the next frame.
151. **Block W, the walkers**:
     (a) A fire press that a walker of the character's takes (it goes off, takes off or is let go) does nothing else: no
     new walker is dropped with it. Left and right do nothing else while a walker of the character's flies.
     (b) The owner's jump makes its walkers jump only when the character is idle and the walker walks (rests on a floor).
     (c) The herd: the walkers after the first make no draws when they are dropped. The 24 frames after a drop in the
     air come from the order of the frame (the clock runs before the rope or the jump ends), not from a rule of its own.
     Before any `in_herd` is given the herd is 1.
     (d) The water rule is tested at the spot of the step (the start when blocked), and only the y of that spot is changed.
     (e) "Moved" up a step: the climb tests y - 1 .. y - 4 px at x + dx with the walk test, and a walker that climbs 4 px
     with wall angle > 0 also wishes to jump.
     (f) The launched walker's walker walks right when the launched walker's x speed was 0 or more, left otherwise.
     (g) A released flying walker only falls; it does not walk again when it lands, and goes off at its fuse.
     (h) Walkers may be dropped in a jump, as all dropped bodies.
152. **Block X, the diggers**:
     (a) The tool starts in frame E + 1 (firing shows for one row, E), and its first step (the cut, the bite) is in
     that same frame. Is that right, or does the first step come one frame later?
     (b) The state words: the code has `cutter` and `borer`. Like the thruster, neither is solid to others.
     (c) "A press" of up or down: the code moves the cutter's aim by 8192 in every frame the key is held, as for the
     other aims, kept within 24576 .. 40960. An aim that is not one of the three (from before) is only kept within
     those. The aim can still be moved during the cut, and the slope follows it from the next frame.
     (d) A cutter that stops in step 5 also takes the fall of "When it stops". Its time still counts down only when it
     goes on.
     (e) The borer's "at rest" is "not moving" (02): speed 0, not in water, no gravity in the last pass.
     (f) The cutter hits first and then cuts; the borer cuts and then hits. The close hits draw as Block H's.
     (g) Without the cases' pictures the tools cut nothing (the shapes are given by the rules, as the uppercut's).
153. **Block C, boxes and sickness**:
     (a) "Under control": the code takes the player in every state but sliding, tumbling, blown, skimmed, getting up,
     dying and drowning. Which states are they?
     (b) "Meets a box as land": the code gives it 02's response to land, by state (a falling character lands on a box),
     not only the plain rebound. Boxes also hold characters up, and stop walkers and the rope as land does. Bodies
     (projectiles, traps, kegs) pass through boxes.
     (c) The near pickup comes right after the character's behaviour step (before what that step sends off). Boxes are
     taken in the order of their numbers.
     (d) The draw of a box picked up in flight comes after the frame's draws for knocks of that flight.
     (e) `k<i>_holds` given means no draw; the draw is made only with `box_weights` and nothing given.
     (f) Clouds run after the herds, after the bodies' behaviour steps and before the characters act. A cloud that
     gets old in a frame is gone before the sickening of that frame. With several clouds, each one makes sick in turn,
     and a character made sick by the first does not draw again for the second.
     (g) Sickening counts every character still in play (also the dying), by number. The dose is replaced, never added.
     (h) The sick dose now lives with the character (`sick_dose`); the turn's sickness step reads it there.

143. **The twin gun's cases** (4b):
     (a) y003, the second shot (row 15652): it met a character at (115194310, 35827565). That is on the line of the code,
     327 steps on, but none of the three characters of the run is there, nor any other body. The code meets nothing.
     (b) The pause after the first shot begins in the shot's frame in all 20 runs, whatever was met, and the code now does
     the same. With damage it ends 132 rows after the last row with somebody active, in the runs as in the code (149 in
     y005, 17 more). In y014 nobody was hurt, and it ends 48 rows after that row. By 09, part 4, the code has 12. What
     takes the 36 frames more?
     (c) The code pauses in the same way after the first arrow. Nothing recorded shows that yet.

154. **Settings on the play page** (message 2026-12-18-02):
     (a) The herd's size: 10, Block W, says `in_herd` is chosen before the use, not its range. The page offers 1 to 10.
     (b) The beam's shapes and the cutters' outlines are not specified; the page has placeholder shapes (5 beams of
     slopes -1 to 1, discs for the cuts). Beam and cut damage on the page follows those, not the game's.
     (c) The tool to pick a character is left out at practice, as there is only one player character.

155. **The movement tool cases** (4e, message 2026-12-17-17). Every first difference is one of these, and in each the
     runs go against 10, Block M, or past it. The code follows the spec; nothing was changed to fit the runs.
     (a) **The key that ends a tool.** 10 says the fire key ends the thruster, the glider and the spring rope. In the
     runs the jump key (`in_jump`) does: every thruster run (m021, m022, m025, m026, m028: falling with vx 0, or
     standing at rest), every spring rope run (m023, m024, m027, m029), and two glider runs (m005, m020). Which key is it?
     (b) **The glider opening by itself.** 10 says it opens at the end of the frame. 03, step 6, turns a jumper with
     vy0 >= 8 px into tumbling first, and 02 then shows angle 0. In the runs the angle goes on (m001, m004, m005, m006,
     m008, m009, m014, m015, m018), and the glider keys already act in the opening frame (m001, m006, m008: vx ± 7864,
     vy - 7864). Does the opening come before the fall check, and before the keys of the behaviour step?
     (c) **The fire key in `landing`.** m002, frame 11974: the glider opens from landing (vx and vy -7864 from the keys),
     then lands again. 10 lets it open only from jumping, rope_fall and falling.
     (d) **The landing after a glide.** Every glider landing in the runs is `land_gentle` (m003, m007, m010, m011, m012,
     m013, m016, m017, m019, m020); the code chooses short or long by speed, as for a jump. 03 only says `land_gentle`
     has the short step. When is a landing `land_gentle`?
     (e) **`push` on the spring rope.** Left or right held there shows `push` 1 (m023, m024, m027). 10 does not say the
     spring's keys set the push flag; 04's rope keys do. Do they, and does a pushed spring rope double its speed after a
     hit as 04 says?
     (f) **From the thruster to the spring rope.** m029, frame 2816: thrusting with the spring rope in hand, the jump key
     ends the thruster and the spring rope takes hold in the same frame (rest from that place, weapon then `other`). 10
     lets it catch only a walker that walks off an edge.

156. **The dropped charge's cases** (4f, message 2026-12-17-18). Apart from `rng`, z002, z003 and z004 are exact in step.
     (a) **What a dropped weapon draws.** The code takes 06's launcher draws: one at the fire press and one when the
     body is made from the ground. In the runs a drop draws neither. From the ground (z003, z004) the press frame and
     the frame the body is made have 0 draws, then 2 in each frame it moves. From the rope (z001, z002) the drop frame
     has 2 (the body's first behaviour step), where the code has 3. Blocks B and P do not say. Is it "no draw at the
     press or at the making, for dropped weapons", or for every Block B body? The thrown big bouncer has the
     same (z005, frame 34495: 2 draws, the code 3), which points to every Block B body.
     (b) **A dropped body and the character that dropped it from the rope.** z001, frame 8380: the charge starts 3.5 px
     from its dropper on the rope. The dropper is earlier in the movement order, swings away, and the charge's sweep
     then meets it where it now is (06: "the character at the position it has at that moment"). The code bounces off
     its left face; the run flies on untouched. Is the dropper not tested by its own new body, or for how long?
     The trap has the same point (4g, v005, frame 19895): dropped from the rope, it meets its dropper in its first
     step and bounces back down; the run flies on. Later in the same runs traps do meet characters, so 10's "it
     meets land and characters" holds otherwise.

157. **The close-hit cases** (4h, message 2026-12-17-19). The hits themselves are right in every run (`hit_close`,
     push, damage, state). (a), (b) and (e) are answered by the specs of 2026-12-18; 24 of 28 runs are exact now.
     (c) **Up or down in the frame of a swing's press.** 10 now says that they do not move the aim, "the same for every
     weapon that fires at once from the press". But the twin gun's runs do move it in the press frame (4b, y019 frame
     1858 and y020 frame 11426: aim 25600 to 25088 and to 26112, exact now), and in h014 the swing's aim stays also in
     the frame after the press (frame 1394, firing, up still held), where the code moves it. Which weapons, and which
     frames? The code still moves the aim, so 4b stays exact.
     (f) **The uppercut's own user.** h022, h025 and h026: the character that uses the uppercut shows `fall_hurt_gate` 50
     from its take-off frame (h025 frame 1104). 08's list names only the struck characters. Does the take-off set it?
     (d) **`hit_close` where no close hit can be.** h019, frame 2595: c2, standing, is marked hit while nobody swings (the
     swinger is in after_shot; c0, hit before, tumbles nearby; c2 does not move). h025, frame 1163: c1, sliding and 120
     px away from the uppercut, is marked hit in the frame its fall check makes it tumbling. What does the column
     count there?

158. **More Block P cases** (4f again, message 2026-12-17-20).
     (a) **The fuse setting.** The 4f files have no `c<k>_fuse_setting` and no `c<k>_bounce_high`, which the README
     says come as in 4a. The small splitter takes its fuse from the setting: z009 starts with 2000, z011 to z013 with
     3000; without the column the code takes 1000. Can the files carry the two columns?
     (b) **`p_resting` -1.** z006, z007, z008 (big bouncers) and z011 (a small splitter) show -1 from the body's
     first row until it comes to rest (then 1). The other runs show 0 there, and 10 lists the column as 0/1. What
     does -1 say?
     (c) **Which small splitter.** 10's table gives 5 / 30 / 30 / 0 / 45 "in the settings of the cases" and
     4 / 27 / 30 / 0 / 40 "in another setting", without a key. The code now takes the first (z009 has 5 pieces;
     the message called it a splitter-4 with 4). Which header key chooses?
     (d) **The small splitter's damage.** z009, frame 12744: c1 stands 8 px beside the lying splitter (D 18, S 0)
     and loses 16; the code takes 14. The pieces go nowhere near it.
     (e) **Pieces that go off at once** (z011 to z013, the last frame). The code now makes them go off there, as
     10 says, but the damage and the push differ (z011: c0 loses 73, the code 86). These runs have no `q<i>_`
     columns, so the pieces' starts are drawn; the draw count of a body lying still is the open point of 10. In
     z009 and z010 (both bodies lying still) the generator after the blast frame is exact with the blast's 3 draws
     and 2 per piece in its first behaviour step. So 3 draws seems right; can a run like z011 carry where its
     pieces start, or the pieces' blasts?

A case with `aim_fold_rule` on is refused, because 04 does not cover it.

## Answered

By the specs of 2026-12-18 (08 and 10, with message 2026-12-18-03):

- 157a, **the fall-hurt value after a close hit**: 08, "Every kind of hit, and k". The swing and the uppercut set it,
  the chop does not.
- 157b, **the state while chopping**: 10, "The chop": `chopping`. The runs show firing in the press frame and chopping
  from the next one, which the code now does with the same frames as before.
- 157e, **water damping in 4h**: the cases carry `c<k>_water_damping`.

By message 2026-12-18-01 (the specs 03, 08, 09 and 10):

- 122, **walking off an edge**: 08, "Walking off an edge". The character goes to the back on the `stop_pause` row.
- 126, **which weapons end the attack**: 10, "Which weapons end the attack". The beam pack is open; `other` see 126 above.
- 128, **the message after a turn with no damage**: 09, part 4. `activity` 100, counting down, with one draw. Start
  value `turn_message`, which the six runs of the message have already.
- 130, **how the shown health moves**: 09, part 4. A tenth of the way each frame, to the goal once within a pixel.
- 134, **idle frames after a select**: setting keys start the count again; `in_setting` comes in the next export. The
  code takes a change of the throw settings between two rows as one.
- 144, **when a swap counts**: 09, part 4. The order changes in the 17th frame; the next step waits for the swap.

Of 137, 141 and 142, by message 2026-12-17-15:

- 137c, **the angles of the pieces**: 10, Block P, "Pieces", step 2. The formulas count, as in the code.
- 141a, **how the spring rope attaches**: 10, Block M, "Attaching".
- 141c, **the thruster's fuel**: 10, Block M, step 4. It runs until the fuel is 0 or less.
- 142a and 142c, **the order in a trap's step and its draw**: 10, Block D, "The order inside one behaviour step".

120. **The order of the teams' bars**: 09, part 4, "the bars of the teams' health". They stand by side, and a whole side
     swaps at once.
135. **How long the thrower of a bouncer stays in `after_shot`** and 136. **the same for the others, and how a dropped
     weapon is used**: 10, "The wait in after_shot, for every weapon", and Block P, "Using a dropped weapon (from the
     ground)". The second is not checked on recordings.
108. **The player's own selects** and the late ones inside a turn: not settled, see 121 and 123.
109. **Who still counts as waiting for its first turn**: 09, parts 1 and 4, and 05, `c<k>_start_state`.
110. **The weapon that the game picks**: 09, part 2, "The weapon at the turn start", and 05, `o<j>_raised`. The code has the
     right weapon at the start of 50 of the 51 runs, and in f035 another player. It gives one to a character in its
     starting state too, as the placing tool is not covered.
111. **Which team leaves**: those runs are gone.
112. **The full gravity**: 05, `gravity_full`.
113. **Damage that is not shown yet when the run begins**: 05, `c<k>_damage_pending` and `first_display_done`. When that mark
     is cleared is open (`src/unrecorded.rs`).
114. **Bodies that nobody describes**: 05, `other_places` and `g<k>_place`. For what is left see 133.
115. **When the turn start happens**: 09, part 2, "Turn start".
116. **The clock after a wait that ran out by itself**: 09, part 2, "The start wait's end".
117. **Waits between turns**: 09, part 4, "The time from the end to the next start wait". For what is left see 128, 129
     and 131.
118. **Health lost in a still frame, without a hit**: 09, part 4, the sickness step.
119. **The state `other`**: those runs are gone.
1. **How `angle` changes in flight**: 02, "The rolling angle".
2. **The clock on the first standing row after a recovery**: 03, "Clocks"; a leftover without effect.
3. **`land_gentle`**: the short landing's step. The two `..._after_fire` kinds came with 08.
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
33. **The frame in which the launcher's fire key goes down**: `weapon_in_use` becomes 1 at once (06),
    so the idle count stays 0, and up or down already moves the aim.
29. **The shot's end and dying**: 08. `after_shot` and `shot_done` last one row each; only a projectile in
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
56. **A grave's place in the movement order**: 08, "The grave's movement", "Its place in the movement order". The code reads
    `g<k>_list_index` if a case has it, and counts the bodies it knows of if not.
57. **More about the weapon used in a jump**: 08, "The jump and landing after a weapon used in the air". It
    needs `weapons_on`, and `weapon_in_use` stays 0.
58. **The worked example of the grave's movement**: 08, corrected there. The contact at y = 41578961 is
    the second.
60. **Who is in which team**: 05, "New header keys", `c<k>_team`, and 08, "Its behaviour step". A grave has
    the team of the character whose death made it. 2b carries the key, and `g<k>_team` for the graves;
    without it the code takes all characters for one team. See also 83.
61. **The place of a weapon select among the events**: 03, "Input events". A select that is input comes
    first, before the held keys and every other event. Corrected by message 2026-12-16-06: the late ones
    are not input but made by the turn logic after the step (03, "Late selects"). The cases count
    those in `in_select_late`.
62. **The idle count after a select in `rope_shot`**: 03, "Weapon select". It stays 0, as step 3 does not
    count while `weapon_in_use` is 1. In the frame in which the rope takes hold it goes to 1, as at
    every attach.
63. **A select while weapons are not enabled**: 03, "Weapon select". Not known, as every recorded select has
    `weapons_on` 1. It raises the weapon until a case shows otherwise.
7. **Aiming with up and down** with a weapon that is neither the rope nor the launcher: 05, "How an `other`
   weapon is aimed and used". Without the keys the code leaves the aim alone.
64. **Aiming `other` weapons** and 65. **firing them**: the same place in 05. The code follows the keys
    `o<j>_...` and the column `other_kind`. See also 73, 79 and 80.
66. **The rope's aim floor at a select**: 03, "Weapon select", the aim. Only in aiming and standing; all
    other states keep the aim. Waiting counts as standing, see 71.
67. **A select in the frame in which a shot from the air attaches**: 03, "Late selects" and "What a late
    select does". The two (w024 frame 36386, w094 frame 21933) are late ones, and do nothing in their
    frame. The cases have them in `in_select_late`.
68. **An idle count that starts again by itself**: 03, step 3, "Idle restart". The code follows
    `in_idle_restart`. Recorded once (w009, frame 15281).
69. **A hard-landing mark that goes away early**: 03, step 8, getting_up. It is cleared once the clock is at
    44136 or more. Recorded once.
70. **A turn that ends on the rope**: 04, "Contacts end the turn's rope". It depends on `turn_end_hold` and
    on moving.
71. **Selecting the rope in waiting**: 03, "Weapon select", the aim. It is raised as in standing.
72. **Two selects in one frame**: 05, after the table of coming columns. Not recorded; the code refuses a
    case that shows them.
73. **The keys for `other` weapons**: 05, "How an `other` weapon is aimed and used". `o<j>_aim_step` came later. In
    w081 and w082 it is the end of the turn that makes the character stand (04, "When the turn ends").
    A run that did not fit is dropped. See also 76 to 78.
74. **A slider that meets land and somebody at the same step**: 08, the step over an edge. The land comes
    first; whoever blocks the step up gets a knock, and the slider then takes the step.
75. **Which outline tests see the character that was just hit?** All of them (08, "Every outline test sees
    solid characters"), also for a jumper beside somebody: point (a) of message 2026-12-16-08 was wrong.
    A jumper that rises against somebody's underside keeps its vx times friction, and only its vy
    becomes 0; land takes both (08, "Any other moving character runs into a solid one").
76. **A weapon with `o<j>_in_air` 1, used in a jump**: 08, "The jump and landing after a weapon used in the
    air". It sets the power and changes nothing else. `jump_after_fire` and `land_after_fire` belong to
    `jump_weapon` alone. This rests on w030.
77. **Keys without a known value**: 05, "How an `other` weapon is aimed and used", values seen. Unknown is an
    aim range of 0 to 65536, charged 0, power 0, after_shot -1 and in_air 0. An after_shot of -1 is
    predicted as 0.
78. **An `other` weapon fired from the rope**: the same place in 05. The character's `power` becomes `o<j>_power`
    (06, "The character's own columns at a use from the rope"). What else it does, and which weapons can be
    used there, a later weapon spec will give.
81. **Fire in rope_fall after a use from the rope**: 04, "In rope_fall", and 06, the same place as for 78,
    corrected there. It shoots the rope again as ever, whatever `weapon` and `weapons_on` say.
82. **The idle count in the frame in which a turn starts**: 09, part 2, "Turn start". A key starts the turn
    before the step (1), the wait's own time after it (0). For what is left see 85.
83. **When a grave of nobody in the run acts**: 05, `g<k>_team`. Any place gives the same rows.
84. **When low gravity ends**: 09, part 2b, with the first death after the turn at the latest. b424 and b459 have
    the column `gravity_now`, and the grave of b459 is exact.
85. **What raises the weapon at a turn start**: 03, "The game's own selects only take the weapon", and 09, part 2,
    "The weapon at the turn start". Only idling does.
86. **How long the work in still frames takes**: 09, part 4, "One step per still frame, and how long each holds".
    For what is left see 94.
87. **The test at the retreat's end**: 09, part 2, "The retreat's end". Only projectiles in flight hold it up.
88. **The weapon after a turn start by a key**: 09, part 2, "The weapon at the turn start". It is the last one of
    the character itself, after any start.
89. **Settings without a header key**: 09, part 6, "Header keys". The cases do not carry them yet. The retreat
    differs by weapon; see also 92.
90. **Effects and events between turns**: 09, part 6. For objects and water see 97.
91. **A select in the frame in which the turn ends**: 09, the end of part 6. It acts, and then the end puts the
    weapon away. No row names such a weapon, so a case with one is refused.
92. **The turn end of a weapon without a retreat**: 09, part 6. It is a retreat of one frame: the use, the pause
    and the end come in three frames.
93. **The short settling times after a turn**: 09, part 4. 12 goes before 36. For what is left see 102.
94. **How fast the shown health counts down**: 09, part 4. All of it goes at once; what moves are the bars of the
    teams. For what is left see 98 and 99.
95. **Giving up**: 09, part 6. Surrendering takes the team out of the game. Corrected by message 2026-12-17-07, see
    100.
96. **A use in rope_fall**: 09, part 2. There is none, and the 27 were turn ends.
97. **Objects that drop in and rising water**: 09, part 6. A later spec says what they do. The code has neither.
98. **When the damage display comes without a message**: 09, part 4, step 1. When the mark of the first display is
    cleared is not traced (`src/unrecorded.rs`). For the team hurt most see 104.
99. **The largest team total**: 09, part 4, step 1. It is the largest of the whole game, and only grows.
100. **The turn of a team that surrenders, and skipping on the rope**: 09, part 6, "Giving up". Both end the turn in
    the frame after the fire press, with no retreat and no pause.
101. **`o<j>_select_clamp` and the game's own selects**: 03, "The game's own selects only take the weapon". The clamp
    comes with every select of the weapon. Not recorded.
102. **Drowning before the first turn**: 09, part 4. Any change of state ends "has not had its first turn".
103. **The range of the swung weapon**: 05, kind A. Its upper limit is 55705, and the files say so now.
104. **Several characters hurt in the same frame**: 09, part 4, step 1. What counts is the team that took the largest
    single loss of the turn, and of equal ones the first. For what is left see 107.
105. **A hard landing that stops at once**: 09, part 2, "Losing control ends the turn at once". The state after the
    behaviour step counts, so whoever gets up in the same frame keeps the turn. Not recorded.
106. **`hurt_keeps_turn` and dying or drowning**: the same place. With 1 the turn ends only when the character is gone.
107. **The size of a loss**: 09, part 4. The health really taken off counts, and drowning counts as all that was
    left.
79. **A wide aim step whose key still waits**: 05, `o<j>_aim_step`. The key still puts a standing or walking
    character in aiming, with the rounding of an entry, only without the step. Not recorded.
80. **Entering aiming with `o<j>_aim_step` 0 or -1**: 05, the end of the same text. The aim stays as it is,
    however aiming is entered.
34. **Several characters thrown by one blast**: 08, "The movement order", "One blast, several characters".
35. **Places the case does not show**: 08, the paragraph of that name, and 05, "When `list_index` is
    taken". The place is taken from the row. For graves see 56.
36. **Standing on somebody's head**: 08, "Every outline test sees solid characters".
37. **Walking and reeling**: the same place in 08. Both see solid characters; for walking see 54.
38. **A knock or a head-butt as a contact**: 08, "What every character contact shares with a land
    contact" and "Counting". It does not count toward the two contacts of a frame.
39. **Land and a character at the same step**: 08, "Land first".
40. **`skimmed`**: corrected by message 2026-12-16-03. A water skim sets it, and its rules are those of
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
