extends RefCounted
## Replay a camera path in deterministic, equally sized blocks of measured frames.

var phases: Array[Dictionary] = []
var seeks := false
var block := 1

func read(path: String, map: Vector3i, levels: Vector2i, frames: int) -> String:
	var source := FileAccess.open(path, FileAccess.READ)
	if source == null:
		return "cannot open camera path"
	var parser := JSON.new()
	if parser.parse(source.get_as_text()) != OK:
		return "invalid camera JSON at line %d" % parser.get_error_line()
	var raw: Variant = parser.data
	if not raw is Array or raw.size() < 2 or frames < 2 * raw.size():
		return "need at least two camera phases and two measured frames per phase"
	var names := {}
	var zs := {}
	var motion := false
	var sequence: Array[Dictionary] = []
	for item: Variant in raw:
		if not item is Dictionary:
			return "camera phase must be an object"
		var title: Variant = item.get("label")
		var z: Variant = item.get("z")
		var start: Variant = item.get("from")
		var stop: Variant = item.get("to")
		if not title is String or not title.replace("-", "_").is_valid_identifier() or names.has(title):
			return "camera labels must be unique identifiers, with hyphens allowed"
		if not _integer_in(z, levels.x, levels.y) or not _point_in(start, map) or not _point_in(stop, map):
			return "camera phase %s is outside the save map or has invalid tile coordinates" % title
		names[title] = true
		zs[int(z)] = true
		var origin := Vector2(float(start[0]), float(start[1]))
		var end := Vector2(float(stop[0]), float(stop[1]))
		motion = motion or origin != end
		sequence.append({"label": title, "z": int(z), "from": origin, "to": end})
	if zs.size() < 2 or not motion:
		return "camera path needs views at two heights and at least one pan"
	phases = sequence
	seeks = true
	block = floori(float(frames) / phases.size())
	return ""

func fixed(centre: Vector3i, frames: int) -> void:
	var tile := Vector2(centre.x, centre.y)
	phases.assign([{"label": "diagnostic", "z": centre.z, "from": tile, "to": tile}])
	seeks = false
	block = frames

func sample(frame: int, frames: int) -> Dictionary:
	var i := mini(phases.size() - 1, floori(float(frame) / block))
	var first := i * block
	var last := frames - 1 if i == phases.size() - 1 else first + block - 1
	var t := float(frame - first) / maxi(1, last - first)
	var phase := phases[i]
	var start: Vector2 = phase["from"]
	var stop: Vector2 = phase["to"]
	return {"label": phase["label"], "z": phase["z"], "tile": start.lerp(stop, t)}

func _point_in(point: Variant, map: Vector3i) -> bool:
	return point is Array and point.size() == 2 and _integer_in(point[0], 0, map.x - 1) and _integer_in(point[1], 0, map.y - 1)

func _integer_in(n: Variant, lower: int, upper: int) -> bool:
	return (n is int or n is float) and n >= lower and n <= upper and floorf(n) == n
