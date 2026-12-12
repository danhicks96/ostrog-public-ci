extends Control
## A procedural portrait for the inspect panel (#192, WP-08 8.4 third increment):
## the person's head and shoulders drawn from the same gene rows as the world
## sprites (agent_row fields 6-11, 16-18, 22), so the panel face is the same
## person the watcher sees on the ground. No new art: shapes only, in the
## palette ramps the sheets already swap (assets.palette + swaps.json groups).
##
## show_person(row, art) sets the genes and redraws; variant_key(row) is the
## deterministic summary the gd_test guard asserts on.

var figure = preload("res://scripts/render/illustrated_person.gd").new()
var full := false
var extent := Vector2(88,96)
const W := 88
const H := 96

var g := {}
var assets   # the shared assets.gd instance (palette + swaps), set by main.gd


static func variant_key(row: Array) -> String:
	## The drawn identity of a person, in one line: same key, same portrait.
	return "%s,%s,%s,%s,%s,%s,%s" % [
		row[6], row[7], row[8], row[9], row[10], row[11], row[16],
	]


func _init() -> void:
	clip_contents = true
	mouse_filter = MOUSE_FILTER_IGNORE
	figure.portrait = true
	add_child(figure)
	resized.connect(_fit)

func _ready() -> void:
	custom_minimum_size = extent
	_fit()

func _fit() -> void:
	if figure.row.is_empty(): return
	var height: float = minf(size.y / (49.0 if full else 28.0), size.x / (39.0 if full else 28.0))
	if full and figure.row[16] > 0: height *= 0.78
	figure.scale = Vector2(height*[0.92,1.0,1.12][figure.row[6]%3],height)
	figure.position = Vector2(size.x*0.5, size.y * 0.92 if full else height*44)

func _draw() -> void:
	if g.is_empty(): return
	var at := size*0.5
	draw_circle(at,minf(at.x,at.y)*0.97,Color("28424b"),true,-1,true)
	draw_arc(at,minf(at.x,at.y)*0.97,0,TAU,72,Color("517078"),1.25,true)



func show_person(row: Array, art: Dictionary, look: Dictionary = {}) -> void:
	g = {
		"body": row[6],
		"skin": row[7],
		"hair_style": row[8],
		"hair": row[9],
		"cloth": row[10],
		"cloth_colour": row[11],
		"child": row[16] == 1,
		"injured": row[17] == 1,
		"elder": row[18] == 1,
		"plan": art.get("plan", "biped"),
		"has_hair": art.get("hair", true),
		"body_set": art.get("body", "human"),
	}
	figure.visible = row[4] == 0
	if figure.visible:
		var pose := PackedInt32Array(row)
		pose[5] = 0
		pose[15] = 0
		figure.dress(pose,0,art,assets.swaps,look)
		figure.advance(1.6,-1,null,null)
		figure.phase = 1.0
		_fit()
	queue_redraw()


func _ramp(group: String, idx: int, step: int) -> Color:
	## The colour the sheets would use for this gene: swaps.json's target ramp
	## entry at a mid step, looked up in the palette by name.
	if assets == null or assets.swaps.is_empty() or not assets.swaps.has(group):
		return Color(0.6, 0.55, 0.5)
	var targets: Array = assets.swaps[group].get("targets", [])
	if targets.is_empty():
		return Color(0.6, 0.55, 0.5)
	var entry: Array = targets[absi(idx) % targets.size()]
	var name: String = entry[clampi(step, 0, entry.size() - 1)]
	if name.begins_with("#"):
		return Color(name)
	for p in assets.palette:
		if p.get("name", "") == name:
			return Color(p["hex"])
	return Color(0.6, 0.55, 0.5)
