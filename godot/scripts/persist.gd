extends RefCounted
## Save ring, autosave schedule, bookmarks and settings persistence for the client.

const RING := 3
const SETTINGS_PATH := "user://settings.cfg"
const DEFAULT_RING := "auto"
const REGION_RING_PREFIX := "auto-region-"

var settings := {
	"master": 0.8, "ambient": 0.7, "fx": 0.8, "music": 0.6,
	"director": true, "debug_log": false, "autosave_days": 1.0, "ui_scale": 1.0, "timelapse": false,
	# The key list has been shown once (#181): later launches show it on [?] only.
	"help_seen": false,
	# Readability (#413 A5): feed rate (0 calm, 1 normal, 2 full) and first-run hints.
	"feed_rate": 1,
	# Name tags over people (#1428): 0 off, 1 favourites and followed, 2 everyone up close.
	"name_tags": 1,
	"mood_cues": true,
	"hints_seen": false,
}
var bookmarks := {}  # int -> {"pos": Vector2, "z": int, "zoom": float}
## The ring this session may write. Empty until recovery succeeds or a new ring is reserved.
var ring_name := DEFAULT_RING
var recovery_needed := false

func save_dir() -> String:
	var d := ProjectSettings.globalize_path("user://saves")
	DirAccess.make_dir_recursive_absolute(d)
	return d

func ring_base() -> String:
	return save_dir().path_join(ring_name) if not ring_name.is_empty() else ""

## Try the newest region first, letting the bridge choose its newest readable slot. An
## occupied but unreadable ring is never a write target for the fallback world.
func select_ring(sim: SimHost, resume: bool) -> String:
	var d := DirAccess.open(save_dir())
	var entries: Variant = _ring_entries(d)
	var generations := _occupied_generations(entries) if entries != null else []
	recovery_needed = false
	if resume:
		for i in range(generations.size() - 1, -1, -1):
			var name := _ring_name(generations[i])
			var loaded: String = sim.load_newest_save(save_dir().path_join(name), RING)
			if not loaded.is_empty():
				ring_name = name
				return loaded
	ring_name = DEFAULT_RING if entries != null and generations.is_empty() else ""
	recovery_needed = resume and ring_name.is_empty()
	return ""

## Loading a manual checkpoint can move the clock backwards or change region.
## Never let those ticks compete with snapshots from the previous history.
## A failed load keeps its original write target. A failed reservation leaves
## automatic writes disabled, with manual saving still available.
func load_manual(sim: SimHost) -> String:
	var err := sim.load_from(manual_path())
	if err.is_empty():
		ring_name = ""
		recovery_needed = false
		start_separate_ring()
	return err

## Reserve a distinct flat name so all rings still take the existing lock in `saves`.
## Empty reservations do not become resume candidates or make an untouched legacy ring unreadable.
func start_separate_ring() -> bool:
	if not ring_name.is_empty():
		return true
	var d := DirAccess.open(save_dir())
	var entries: Variant = _ring_entries(d)
	if entries == null:
		return false
	var used := _occupied_generations(entries)
	var generation := 1 if used.is_empty() else maxi(1, used.back() + 1)
	for entry in entries:
		if not entry.ends_with(".reserved"):
			continue
		var reserved := _ring_generation(entry.trim_suffix(".reserved"))
		if reserved >= generation:
			generation = reserved + 1
	for attempt in 8:
		var selected := _ring_name(generation)
		var err := d.make_dir(selected + ".reserved")
		if err == OK:
			ring_name = selected
			return true
		if err != ERR_ALREADY_EXISTS:
			return false
		generation += 1
	return false

static func _ring_name(generation: int) -> String:
	return DEFAULT_RING if generation == 0 else REGION_RING_PREFIX + str(generation)

static func _ring_generation(name: String) -> int:
	if name == DEFAULT_RING:
		return 0
	if not name.begins_with(REGION_RING_PREFIX):
		return -1
	var tail := name.trim_prefix(REGION_RING_PREFIX)
	if not tail.is_valid_int() or tail.length() > 15:
		return -1
	var generation := int(tail)
	return generation if generation > 0 and str(generation) == tail else -1

## An unlistable folder is not proof of an empty ring.
static func _ring_entries(d: DirAccess) -> Variant:
	if d == null or d.list_dir_begin() != OK:
		return null
	var entries := PackedStringArray()
	var entry := d.get_next()
	while not entry.is_empty():
		entries.append(entry)
		entry = d.get_next()
	d.list_dir_end()
	return entries

## Include interrupted staging and backups. Never re-use a ring just because the
## native reader cannot see its unfinished copy.
static func _occupied_generations(entries: PackedStringArray) -> Array[int]:
	var generations: Array[int] = []
	for entry in entries:
		var pieces: PackedStringArray = entry.split(".")
		if pieces.size() < 3 or pieces.size() > 4 or pieces[2] != "hfsave":
			continue
		if pieces.size() == 4 and pieces[3] not in ["tmp", "old"]:
			continue
		if not pieces[1].is_valid_int() or str(int(pieces[1])) != pieces[1] or int(pieces[1]) not in range(RING):
			continue
		var generation := _ring_generation(pieces[0])
		if generation >= 0 and not generation in generations:
			generations.append(generation)
	generations.sort()
	return generations

func manual_path() -> String:
	return save_dir().path_join("manual.hfsave")

func load_settings() -> void:
	var cf := ConfigFile.new()
	if cf.load(SETTINGS_PATH) != OK:
		return
	for k in settings.keys():
		settings[k] = cf.get_value("settings", k, settings[k])
	for i in range(1, 9):
		if cf.has_section_key("bookmarks", str(i)):
			bookmarks[i] = cf.get_value("bookmarks", str(i))

func save_settings() -> void:
	var cf := ConfigFile.new()
	for k in settings.keys():
		cf.set_value("settings", k, settings[k])
	for i in bookmarks.keys():
		cf.set_value("bookmarks", str(i), bookmarks[i])
	cf.save(SETTINGS_PATH)
