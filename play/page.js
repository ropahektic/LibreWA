// Draws the game and passes keys on. What happens in the game is decided by the simulation, which
// lies in this page as WebAssembly (play/src/lib.rs lists its functions).
"use strict";

const MILLISECONDS_PER_FRAME = 20;
// After a long pause (another tab was open) the game goes on from where it was.
const LONGEST_CATCH_UP = 200;
const UNITS_PER_PIXEL = 65536;
const UNITS_PER_TURN = 65536;
// The wind setting goes up to ten of these, to either side.
const WIND_STEP = 1872;
const FRAMES_PER_BLAST = 20;

// The player moves freely in the middle of the window, over this part of its width and height.
const FREE_PART = 0.5;
// However fast it goes, it does not get out of this part.
const VISIBLE_PART = 0.9;
// In this time the camera makes up about two thirds of its way.
const CAMERA_MILLISECONDS = 120;

// The numbers are those of `Key` in play/src/keyboard.rs.
const GAME_KEYS = {
  ArrowLeft: 0, ArrowRight: 1, ArrowUp: 2, ArrowDown: 3,
  Enter: 4, NumpadEnter: 4, Backspace: 5, Space: 6,
};

const COLOURS = {
  sky: "#b9d3dc", water: "#4f7f95", rope: "#5a3d22", shot: "#8a5a2c", sight: "#b3261e",
  body: "#d9772b", target: "#6a5fa8", beaten: "#8f9493", eye: "#23302f", projectile: "#2e2b28",
  blast: "#f2b84b", power: "#b3261e", grave: "#6d7471",
  walker: "#3c6e47", trap: "#5b4a7a", keg: "#9c3d2e", flame: "#e8641c", plane: "#56606b",
  box: "#c9a24a", cloud: "#7fa35a",
};
// The numbers are those of `Kind` in play/src/picture.rs.
const KINDS = {
  shot: 0, walker: 1, trap: 2, keg: 3, arrow: 4, flame: 5, plane: 6, box: 7, cloud: 8, impact: 9,
  target: 10,
};
// The camera goes after these while the player only watches.
const FOLLOWED = [KINDS.shot, KINDS.walker, KINDS.arrow];
const EARTH = [122, 92, 66];
const GRASS = [94, 133, 72];
const GRASS_DEPTH = 3;

const byId = (id) => document.getElementById(id);
const view = byId("view");
const pen = view.getContext("2d");

let simulation;
let mapWidth, mapHeight;
let landImage, landPixels;
let landChanges = 0;
// The place on the map in the middle of the window. Without one, the next picture begins at the
// player.
let camera = null;
let watched = "player";
// The camera has caught up with what it watches.
let hasCaughtUp = false;
// Screen pixels per pixel of the map. Not CSS pixels: those differ where the display is scaled.
let zoom = 1;
let lastTime = null;
let timeOwed = 0;
let lastDrawn = null;
// Where the last picture put the map on the drawing area, for clicks to find their pixel.
let drawnAt = { left: 0, top: 0, scale: 1 };

// ---- Reading what the simulation leaves in its memory ----

// Memory may move whenever the simulation runs, so it is looked up anew every time.
const bytesAt = (start, length) => new Uint8Array(simulation.memory.buffer, start, length);

function text(start) {
  return new TextDecoder().decode(bytesAt(start, simulation.text_length()));
}

/** The numbers listed in play/src/picture.rs, taken in that order. */
function readPicture() {
  const start = simulation.picture();
  const numbers = new Int32Array(simulation.memory.buffer, start, simulation.picture_length());
  let next = 0;
  const take = () => numbers[next++];
  const takePlace = () => ({ x: pixels(take()), y: pixels(take()) });
  const takeList = (takeItem) => Array.from({ length: take() }, takeItem);
  return {
    frame: take(),
    weapon: take(),
    power: pixels(take()),
    speed: takePlace(),
    sight: takePlace(),
    shotBefore: takePlace(),
    shot: takePlace(),
    characters: takeList(() => ({
      before: takePlace(), now: takePlace(),
      rotationBefore: take(), rotation: take(), facing: take(), health: take(),
      framesDying: take(),
    })),
    things: takeList(() => ({ kind: take(), size: take(), before: takePlace(), now: takePlace() })),
    blasts: takeList(() => ({ center: takePlace(), radius: take(), age: take() })),
    graves: takeList(() => ({ before: takePlace(), now: takePlace() })),
    joints: Array.from({ length: (numbers.length - next) / 2 }, takePlace),
  };
}

// ---- Starting ----

async function load() {
  const encoded = byId("simulation").textContent.trim();
  const bytes = Uint8Array.from(atob(encoded), (letter) => letter.charCodeAt(0));
  const { instance } = await WebAssembly.instantiate(bytes, {});
  simulation = instance.exports;
  mapWidth = simulation.map_width();
  mapHeight = simulation.map_height();
  for (let map = 0; map < simulation.map_count(); map++) {
    byId("map").add(new Option(text(simulation.map_name(map)), map));
  }
  listWeapons();
  startMap();
  listen();
  requestAnimationFrame(showFrame);
}

function startMap() {
  const seed = Number(byId("seed").value) >>> 0;
  byId("seed").value = seed;
  simulation.start(Number(byId("map").value), seed);
  simulation.set_rope_reach(Number(byId("rope").value));
  setWind();
  sendSettings();
  drawWholeLand();
  beginAnew();
}

// ---- Weapons and their settings ----

// The bits of `weapon_needs` in play/src/lib.rs.
const NEEDS = { fuse: 1, bounce: 2, target: 4, direction: 8, beam: 16, herd: 32 };
let shownWeapon = null;

/** One entry per weapon in the arsenal, each with what the recorded cases say of it. */
function listWeapons() {
  for (let place = 0; place < simulation.weapon_count(); place++) {
    const isProven = simulation.weapon_is_proven(place);
    const entry = document.createElement("li");
    entry.className = isProven ? "proven" : "";
    entry.innerHTML = '<button type="button"><span class="name"></span><span class="proof"></span></button>';
    entry.querySelector(".name").textContent = text(simulation.weapon_name(place));
    entry.querySelector(".proof").textContent = isProven ? "proven against cases" : "built, hardly tested";
    entry.querySelector("button").addEventListener("click", (event) => {
      event.currentTarget.blur();
      simulation.select_weapon(place);
    });
    byId("weapons").append(entry);
  }
  for (let shape = 0; shape < simulation.beam_shape_count(); shape++) {
    byId("beam").add(new Option(`shape ${shape + 1}`, shape));
  }
  byId("beam").value = Math.floor(simulation.beam_shape_count() / 2);
}

/** Marks the weapon in hand and shows only the settings it goes by. */
function showWeapon(place) {
  if (place === shownWeapon) return;
  shownWeapon = place;
  const entries = byId("weapons").children;
  for (let other = 0; other < entries.length; other++) {
    entries[other].classList.toggle("chosen", other === place);
  }
  if (place >= 0) entries[place].scrollIntoView({ block: "nearest" });
  const needs = place < 0 ? 0 : simulation.weapon_needs(place);
  for (const element of byId("settings").querySelectorAll("[data-need]")) {
    element.hidden = (needs & Number(element.dataset.need)) === 0;
  }
}

function sendThrowSettings() {
  simulation.set_throw_settings(Number(byId("fuse").value), byId("bounce").value === "high");
}

function sendStrikeDirection() {
  simulation.set_strike_direction(byId("direction").value === "left");
}

function sendBeamShape() {
  simulation.set_beam_shape(Number(byId("beam").value));
}

function sendHerdSize() {
  const size = Math.min(10, Math.max(1, Math.round(Number(byId("herd").value)) || 1));
  byId("herd").value = size;
  simulation.set_herd_size(size);
}

/** A new start forgets what was set; the panel still shows it, so it is sent again. */
function sendSettings() {
  sendThrowSettings();
  sendStrikeDirection();
  sendBeamShape();
  sendHerdSize();
}

/** From a point of the window to a pixel of the map, through the same camera the picture used. */
function putTarget(event) {
  if (shownWeapon === null || shownWeapon < 0) return;
  if ((simulation.weapon_needs(shownWeapon) & NEEDS.target) === 0) return;
  const density = window.devicePixelRatio || 1;
  const column = Math.floor((event.offsetX * density - drawnAt.left) / drawnAt.scale);
  const row = Math.floor((event.offsetY * density - drawnAt.top) / drawnAt.scale);
  simulation.put_target(column, row);
}

/** Another rope on the same map. The weapon and the wind stay. */
function changeRope() {
  simulation.set_rope_reach(Number(byId("rope").value));
  sendSettings();
  drawWholeLand();
  beginAnew();
}

function restart() {
  simulation.restart();
  sendSettings();
  drawWholeLand();
  beginAnew();
}

function setWind() {
  const steps = Number(byId("wind").value);
  simulation.set_wind(steps * WIND_STEP);
  byId("wind-strength").textContent = steps === 0 ? "none" : `${steps < 0 ? "←" : "→"} ${Math.abs(steps)}`;
}

/** For another map or a new start: no time has passed there, and nothing glides over from here. */
function beginAnew() {
  lastTime = null;
  lastDrawn = null;
  camera = null;
  timeOwed = 0;
}

// ---- Keys and buttons ----

function listen() {
  window.addEventListener("keydown", keyDown);
  window.addEventListener("keyup", (event) => {
    if (event.code in GAME_KEYS) simulation.key_up(GAME_KEYS[event.code]);
  });
  // Nobody tells the page about keys that go up while another window is in front.
  window.addEventListener("blur", () => simulation.release_keys());
  view.addEventListener("wheel", (event) => {
    event.preventDefault();
    changeZoom(event.deltaY < 0 ? 1.15 : 1 / 1.15);
  }, { passive: false });

  byId("map").addEventListener("change", (event) => { startMap(); event.target.blur(); });
  byId("seed").addEventListener("change", (event) => { startMap(); event.target.blur(); });
  byId("rope").addEventListener("change", (event) => { changeRope(); event.target.blur(); });
  byId("smooth").addEventListener("change", (event) => event.target.blur());
  byId("wind").addEventListener("input", setWind);
  byId("wind").addEventListener("change", (event) => event.target.blur());
  const settings = { fuse: sendThrowSettings, bounce: sendThrowSettings, direction: sendStrikeDirection,
    beam: sendBeamShape, herd: sendHerdSize };
  for (const id of Object.keys(settings)) {
    byId(id).addEventListener("change", (event) => { settings[id](); event.target.blur(); });
  }
  view.addEventListener("click", putTarget);
  onClick("new-seed", () => {
    byId("seed").value = Math.floor(Math.random() * 1000000);
    startMap();
  });
  onClick("restart", restart);
  onClick("copy", copyRecording);
  onClick("close-recording", () => { byId("recording").hidden = true; });
}

/** A button that kept the focus would be pressed again by the space bar. */
function onClick(id, action) {
  byId(id).addEventListener("click", () => { byId(id).blur(); action(); });
}

function keyDown(event) {
  const isTyping = event.target instanceof Element && event.target.matches("input, select, textarea");
  if (isTyping || event.ctrlKey || event.altKey || event.metaKey) return;
  if (event.code in GAME_KEYS) {
    event.preventDefault();
    simulation.key_down(GAME_KEYS[event.code]);
  } else if (event.code === "Tab") {
    event.preventDefault();
    if (!event.repeat) simulation.next_weapon(event.shiftKey ? -1 : 1);
  } else if (event.code === "KeyR" && !event.repeat) {
    restart();
  } else if (event.key === "+" || event.key === "=") {
    changeZoom(1.25);
  } else if (event.key === "-") {
    changeZoom(1 / 1.25);
  } else if (event.key === "0") {
    zoom = 1;
  }
}

function changeZoom(factor) {
  zoom = Math.min(10, Math.max(0.4, zoom * factor));
  // Zooming in and out again should end at true size, not next to it.
  if (Math.abs(zoom - 1) < 0.02) zoom = 1;
}

async function copyRecording() {
  const box = byId("recording-text");
  box.value = text(simulation.recording());
  byId("recording").hidden = false;
  let copied = true;
  try {
    await navigator.clipboard.writeText(box.value);
  } catch {
    // Some browsers keep the clipboard from pages that were opened as files.
    box.select();
    copied = document.execCommand("copy");
    box.blur();
  }
  byId("copied").textContent = copied
    ? "Copied. Save it as a file and run: loam replay <file>"
    : "Select the text and copy it. Save it as a file and run: loam replay <file>";
}

// ---- Time ----

/**
 * Runs the frames that are due, then draws. Smooth motion shows the moment between the last two
 * frames; without it, the picture only changes when a frame has been played.
 */
function showFrame(time) {
  if (lastTime !== null) {
    timeOwed += Math.min(Math.max(time - lastTime, 0), LONGEST_CATCH_UP);
  }
  lastTime = time;
  let hasAdvanced = false;
  while (timeOwed >= MILLISECONDS_PER_FRAME) {
    simulation.advance();
    timeOwed -= MILLISECONDS_PER_FRAME;
    hasAdvanced = true;
  }
  const isSmooth = byId("smooth").checked;
  if (isSmooth || hasAdvanced || camera === null) {
    const elapsed = lastDrawn === null ? 0 : Math.max(time - lastDrawn, 0);
    lastDrawn = time;
    draw(readPicture(), isSmooth ? timeOwed / MILLISECONDS_PER_FRAME : 1, elapsed);
  }
  requestAnimationFrame(showFrame);
}

// ---- Drawing ----

function drawWholeLand() {
  const solid = bytesAt(simulation.land(), mapWidth * mapHeight);
  landPixels = new ImageData(mapWidth, mapHeight);
  for (let pixel = 0; pixel < solid.length; pixel++) {
    if (!solid[pixel]) continue;
    const isNearSky = pixel < mapWidth * GRASS_DEPTH || !solid[pixel - mapWidth * GRASS_DEPTH];
    const [red, green, blue] = isNearSky ? GRASS : EARTH;
    landPixels.data.set([red, green, blue, 255], pixel * 4);
  }
  landImage = document.createElement("canvas");
  landImage.width = mapWidth;
  landImage.height = mapHeight;
  landImage.getContext("2d").putImageData(landPixels, 0, 0);
  landChanges = simulation.land_changes();
}

/** Takes away what blasts have removed. No grass grows in a fresh hole. */
function drawNewHoles() {
  if (simulation.land_changes() === landChanges) return;
  landChanges = simulation.land_changes();
  const solid = bytesAt(simulation.land(), mapWidth * mapHeight);
  for (let pixel = 0; pixel < solid.length; pixel++) {
    if (!solid[pixel]) landPixels.data[pixel * 4 + 3] = 0;
  }
  landImage.getContext("2d").putImageData(landPixels, 0, 0);
}

const pixels = (units) => units / UNITS_PER_PIXEL;
const between = (before, now, part) => before + (now - before) * part;
const placeBetween = ({ before, now }, part) =>
  ({ x: between(before.x, now.x, part), y: between(before.y, now.y, part) });

/** The short way round from one angle to another, as radians at `part` of the way. */
function angleBetween(before, now, part) {
  const half = UNITS_PER_TURN / 2;
  const turn = ((now - before) % UNITS_PER_TURN + UNITS_PER_TURN + half) % UNITS_PER_TURN - half;
  return (before + turn * part) / UNITS_PER_TURN * 2 * Math.PI;
}

/** What the camera looks after: the player, or a shot or a death that the player only watches. */
function findFocus(player, picture, part) {
  const isWaiting = simulation.player_only_watches();
  const shot = picture.things.find(({ kind }) => FOLLOWED.includes(kind));
  const dying = picture.characters.find(({ framesDying }) => framesDying > 0);
  if (isWaiting && shot) return { name: "shot", place: placeBetween(shot, part) };
  if (isWaiting && dying) return { name: "death", place: dying.now };
  return { name: "player", place: player };
}

/** The nearest place to `middle` from which `place` is at most `room` away. */
const keepWithin = (middle, place, room) => Math.min(place + room, Math.max(place - room, middle));

/**
 * Stands still while the focus is in the free middle of the window, and else goes after it, the
 * faster the farther it is behind. So it starts and stops softly and never goes too far.
 * `width` and `height` are those of the window in pixels of the map.
 */
function moveCamera(focus, width, height, elapsed) {
  const { x, y } = focus.place;
  if (camera === null) camera = { x, y };
  if (focus.name !== watched) {
    watched = focus.name;
    hasCaughtUp = false;
  }
  const step = 1 - Math.exp(-elapsed / CAMERA_MILLISECONDS);
  const free = FREE_PART / 2, visible = VISIBLE_PART / 2;
  camera.x += (keepWithin(camera.x, x, width * free) - camera.x) * step;
  camera.y += (keepWithin(camera.y, y, height * free) - camera.y) * step;

  const closest = { x: keepWithin(camera.x, x, width * visible), y: keepWithin(camera.y, y, height * visible) };
  if (hasCaughtUp) {
    camera = closest;
  } else {
    hasCaughtUp = closest.x === camera.x && closest.y === camera.y;
  }
}

/** Makes the drawing area as many pixels large as the window has on the screen. */
function fitToWindow(density) {
  const width = Math.ceil(window.innerWidth * density);
  const height = Math.ceil(window.innerHeight * density);
  if (view.width !== width || view.height !== height) {
    view.width = width;
    view.height = height;
  }
  // Any other size here would stretch the picture.
  view.style.width = `${width / density}px`;
  view.style.height = `${height / density}px`;
}

function draw(picture, part, elapsed) {
  drawNewHoles();
  const [player, ...targets] = picture.characters;
  const place = placeBetween(player, part);
  const density = window.devicePixelRatio || 1;
  fitToWindow(density);
  const { width, height } = view;
  moveCamera(findFocus(place, picture, part), width / zoom, height / zoom, elapsed);

  pen.setTransform(1, 0, 0, 1, 0, 0);
  pen.fillStyle = COLOURS.sky;
  pen.fillRect(0, 0, width, height);

  // From here on, lengths are pixels of the map, with the camera in the middle of the window.
  // The land lies on whole pixels of the screen, or it would shimmer.
  const scale = zoom;
  const left = Math.round(width / 2 - camera.x * scale), top = Math.round(height / 2 - camera.y * scale);
  pen.setTransform(scale, 0, 0, scale, left, top);
  drawnAt = { left, top, scale };
  pen.imageSmoothingEnabled = false;
  pen.fillStyle = COLOURS.water;
  pen.fillRect(camera.x - width / scale, mapHeight, 2 * width / scale, height / scale + mapHeight);
  pen.drawImage(landImage, 0, 0);

  // Numbers stay readable however small the map is shown.
  const textSize = Math.max(8, 11 * density / scale);
  for (const grave of picture.graves) drawGrave(placeBetween(grave, part));
  for (const target of targets.filter(isHere)) {
    drawCharacter(target, COLOURS.target, part, textSize);
  }
  drawRope(picture.joints, place);
  drawShot(picture, place, part);
  drawSight(picture, place);
  if (isHere(player)) drawCharacter(player, COLOURS.body, part, textSize);
  for (const thing of picture.things) drawThing(thing, placeBetween(thing, part));
  for (const blast of picture.blasts) drawBlast(blast, part);
  showWeapon(picture.weapon);
  writeStatus(picture);
}

function drawLine(points, colour, thickness) {
  pen.beginPath();
  points.forEach(([x, y]) => pen.lineTo(x, y));
  pen.strokeStyle = colour;
  pen.lineWidth = thickness;
  pen.lineJoin = "round";
  pen.stroke();
}

function drawRope(joints, player) {
  if (joints.length === 0) return;
  drawLine([...joints, player].map(({ x, y }) => [x, y]), COLOURS.rope, 1.5);
}

function drawShot({ shotBefore, shot }, { x, y }, part) {
  if (shot.x === 0 && shot.y === 0) return;
  const tip = placeBetween({ before: shotBefore, now: shot }, part);
  drawLine([[x, y], [x + tip.x, y + tip.y]], COLOURS.shot, 1);
}

/** While the launcher charges, its power grows from the player toward the sight. */
function drawSight({ sight, power }, { x, y }) {
  if (sight.x === 0 && sight.y === 0) return;
  if (power > 0) {
    drawLine([[x, y], [x + sight.x * power, y + sight.y * power]], COLOURS.power, 3);
  }
  pen.beginPath();
  pen.arc(x + sight.x, y + sight.y, 2, 0, 2 * Math.PI);
  pen.strokeStyle = COLOURS.sight;
  pen.lineWidth = 1;
  pen.stroke();
}

function drawProjectile({ x, y }) {
  pen.beginPath();
  pen.ellipse(x, y, 3.5, 2.5, 0, 0, 2 * Math.PI);
  pen.fillStyle = COLOURS.projectile;
  pen.fill();
}

function fillRect(x, y, width, height, colour) {
  pen.fillStyle = colour;
  pen.fillRect(x - width / 2, y - height / 2, width, height);
}

function fillCircle(x, y, radius, colour, alpha = 1) {
  pen.globalAlpha = alpha;
  pen.beginPath();
  pen.arc(x, y, radius, 0, 2 * Math.PI);
  pen.fillStyle = colour;
  pen.fill();
  pen.globalAlpha = 1;
}

/** Plain shapes, one for each kind in play/src/picture.rs, about as large as their outlines. */
function drawThing({ kind, size }, place) {
  const { x, y } = place;
  switch (kind) {
    case KINDS.shot: return drawProjectile(place);
    case KINDS.walker: return fillRect(x, y - 1, 7, 7, COLOURS.walker);
    case KINDS.trap: return fillRect(x, y, 7, 5, COLOURS.trap);
    case KINDS.keg: return fillRect(x, y - 2, 21, 27, COLOURS.keg);
    case KINDS.arrow: return fillCircle(x, y, 1.5, COLOURS.projectile);
    case KINDS.flame: return fillCircle(x, y, 2.5, COLOURS.flame);
    case KINDS.plane: return fillRect(x, y, 30, 6, COLOURS.plane);
    // Its outline runs from 19 rows above to 9 below, 24 pixels wide.
    case KINDS.box: return fillRect(x - 0.5, y - 5, 24, 29, COLOURS.box);
    case KINDS.cloud: return fillCircle(x, y, size, COLOURS.cloud, 0.35);
    case KINDS.impact: return fillCircle(x, y, 2, COLOURS.blast);
    case KINDS.target: return drawTargetMark(place);
  }
}

function drawTargetMark({ x, y }) {
  drawLine([[x - 5, y], [x + 5, y]], COLOURS.sight, 1);
  drawLine([[x, y - 5], [x, y + 5]], COLOURS.sight, 1);
}

/** A disc that fills the new hole and fades. */
function drawBlast({ center, radius, age }, part) {
  const done = Math.min(1, (age + part) / FRAMES_PER_BLAST);
  pen.globalAlpha = 1 - done;
  pen.beginPath();
  pen.arc(center.x, center.y, radius * Math.min(1, 0.4 + done * 3), 0, 2 * Math.PI);
  pen.fillStyle = COLOURS.blast;
  pen.fill();
  pen.globalAlpha = 1;
}

const isHere = ({ framesDying }) => framesDying >= 0;

/** A stone with a round top, taller than the outline that meets land: that ends 2 pixels below. */
function drawGrave({ x, y }) {
  pen.beginPath();
  pen.moveTo(x - 4, y + 3);
  pen.lineTo(x - 4, y - 5);
  pen.arc(x, y - 5, 4, Math.PI, 2 * Math.PI);
  pen.lineTo(x + 4, y + 3);
  pen.closePath();
  pen.fillStyle = COLOURS.grave;
  pen.fill();
}

/** Grey without health. Whoever dies blinks, the faster the closer it is to the end. */
function colourOf({ health, framesDying }, colour) {
  if (framesDying > 0 && Math.floor(framesDying ** 2 / 300) % 2 === 1) return COLOURS.blast;
  return health > 0 ? colour : COLOURS.beaten;
}

/** A bean with an eye. It fills the outline that meets land: from 9 pixels above to 6 below. */
function drawCharacter(character, colour, part, textSize) {
  const { x, y } = placeBetween(character, part);
  pen.save();
  pen.translate(x, y - 1);
  pen.fillStyle = colourOf(character, colour);
  pen.font = `600 ${textSize}px system-ui, sans-serif`;
  pen.textAlign = "center";
  pen.fillText(character.health, 0, -13);
  pen.rotate(angleBetween(character.rotationBefore, character.rotation, part));
  pen.beginPath();
  pen.ellipse(0, 0, 4.5, 8, 0, 0, 2 * Math.PI);
  pen.fill();
  pen.beginPath();
  pen.arc(character.facing * 2, -4, 1.2, 0, 2 * Math.PI);
  pen.fillStyle = COLOURS.eye;
  pen.fill();
  pen.restore();
}

function writeStatus(picture) {
  const decimal = (number) => number.toFixed(2).padStart(8);
  const [player] = picture.characters;
  const weapon = picture.weapon < 0 ? "none" : text(simulation.weapon_name(picture.weapon));
  const mustWait = weapon !== "rope" && !simulation.may_shoot();
  byId("status").textContent = [
    `weapon   ${weapon}${mustWait ? " (wait for the last shot)" : ""}`,
    `frame    ${String(picture.frame).padStart(8)}`,
    `position ${decimal(player.now.x)} ${decimal(player.now.y)}`,
    `speed    ${decimal(picture.speed.x)} ${decimal(picture.speed.y)}`,
    `state    ${text(simulation.state_name())}`,
    `zoom     ${String(Math.round(zoom * 100)).padStart(8)} %`,
  ].join("\n");
  byId("message").textContent = simulation.is_over() ? "You are out. R restarts." : "";
}

load().catch((error) => {
  byId("message").textContent = `The game could not start: ${error.message}`;
});
