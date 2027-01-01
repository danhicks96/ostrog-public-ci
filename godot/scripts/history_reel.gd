extends Control
## The wizard calls watch() on the active setup worker. Only a published cut
## advances it and only a completed chronicle and installed world allow entry.
## start() is the separate read-only replay API for an already recorded world.

signal finished
signal committed
signal failed(message: String)

var building := false
var entered := false
var phase := ""

## The reel's length: about a fortieth of a second a year, never under 6 or over 20 seconds.
const SECONDS_PER_YEAR := 0.025
const MIN_SECONDS := 6.0
const MAX_SECONDS := 20.0
## How many of the latest lines the feed keeps.
const FEED := 14
## The map is drawn this many pixels a region, and each settlement as a block a little wider
## than its region, so one settlement can be seen at all.
const SCALE := 3
const DOT := 5
## How the Legends map draws a ruin (view::legends map_rgb).
const RUIN := Color8(20, 18, 24)

var sim = null
var first := 0
var last := 0
var size_v := 0
## realm year -> PackedStringArray of that year's lines.
var lines_by_year := {}
var elapsed := 0.0
var length := MIN_SECONDS
var shown_year := -1
var done := false

var map_rect: TextureRect
var year_l: Label
var feed_l: RichTextLabel
var skip: Button
var timeline: ProgressBar
var hint_l: Label
var feed: Array = []
## The country with nobody in it (the map before the first year), as bytes and drawn large.
var base := PackedByteArray()
var base_big: Image
## Settlements living and in ruins in the year shown.
var living := 0
var ruins := 0

## How long a history of `years` years plays.
static func length_for(years: int) -> float:
	return clampf(years * SECONDS_PER_YEAR, MIN_SECONDS, MAX_SECONDS)

## The realm year shown `t` seconds into a reel of `length` seconds over first..last.
static func year_at(t: float, length: float, first_year: int, last_year: int) -> int:
	if length <= 0.0 or t >= length:
		return last_year
	return first_year + int(floor((last_year - first_year) * clampf(t / length, 0.0, 1.0)))

## How a realm year reads, counted back from the portal (`last` is the year before it).
static func when(year: int, last_year: int) -> String:
	var back := last_year - year + 1
	return "the year before the portal" if back == 1 else "%d years before the portal" % back

## Watch the ongoing construction. No clock, seek or input advances the simulation.
func watch(p_sim) -> void:
	building = true
	sim = p_sim
	_build()
	year_l.text = "Preparing the region"
	hint_l.text = "Only completed work appears here. The region will open when its history is recorded."
	skip.text = "Enter the region"
	skip.disabled = true
	timeline.hide()
	feed_l.bbcode_enabled = false

func _read_progress() -> void:
	var cut: Dictionary = sim.poll_history(base_big == null)
	if cut.is_empty():
		return
	if cut.has("error"):
		set_process(false)
		sim = null
		failed.emit(str(cut.error))
		return
	var complete := bool(cut.ready)
	var count := int(cut.completed)
	var total := int(cut.total)
	phase = str(cut.phase)
	last = int(cut.realm_years)
	living = int(cut.living)
	ruins = int(cut.ruins)
	if cut.has("terrain"):
		size_v = int(cut.size)
		base_big = Image.create_from_data(size_v, size_v, false, Image.FORMAT_RGB8, cut.terrain)
		base_big.resize(size_v * SCALE, size_v * SCALE, Image.INTERPOLATE_NEAREST)
	if base_big != null and shown_year != int(cut.year):
		_paint_cut(cut.marks, int(cut.region))
		# The base map can arrive before the year-zero settlements.
		if last > 0:
			shown_year = int(cut.year)
	feed_l.text = "\n".join(cut.lines)
	hint_l.text = "Realm year %d   •   %d settlements   •   %d ruins   •   White marks the chosen region." % [shown_year, living, ruins] if shown_year >= 0 else "Preparing the chosen region."
	timeline.visible = phase in ["realm", "valley", "archives"] and total > 0
	if timeline.visible:
		timeline.max_value = total
		timeline.value = count
	match phase:
		"map": year_l.text = "World map complete."
		"terrain": year_l.text = "Terrain complete."
		"realm": year_l.text = "Realm history  •  %d of %d years complete" % [count, total]
		"valley": year_l.text = "Valley history  •  %d of %d years complete" % [count, total]
		"traces": year_l.text = "Valley preparation complete."
		"archives": year_l.text = "Ancient archives  •  %d of %d regions complete" % [count, total]
		"opening": year_l.text = "Recording the opening chronicle"
	if complete:
		done = true
		year_l.text = "History recorded. The region is ready."
		if size_v == 0:
			map_rect.hide()
			feed_l.text = "This setup has no wider realm."
			hint_l.text = "The opening chronicle is ready."
		skip.disabled = false
		committed.emit()

## Markers arrive from that year's actual realm. Keep settlement counts separate
## from pixels, since deep and surface sites can occupy the same region.
func _paint_cut(marks: PackedInt32Array, region: int) -> void:
	var img: Image = base_big.duplicate()
	var bounds := Rect2i(0, 0, img.get_width(), img.get_height())
	for k in range(0, marks.size() + 2, 2):
		var i := region if k == marks.size() else marks[k]
		var rgb := 0xffffff if k == marks.size() else marks[k + 1]
		var colour := Color8((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255)
		@warning_ignore("integer_division")
		var x := (i % size_v) * SCALE + SCALE / 2 - DOT / 2
		@warning_ignore("integer_division")
		var y := (i / size_v) * SCALE + SCALE / 2 - DOT / 2
		img.fill_rect(Rect2i(x, y, DOT, DOT).intersection(bounds), colour)
	map_rect.texture = ImageTexture.create_from_image(img)

## Start on the world the sim holds. False when it has no world beyond the valley, and then
## there is nothing to show.
func start(p_sim) -> bool:
	sim = p_sim
	size_v = int(sim.legends_map_size())
	last = int(sim.realm_year())
	if size_v <= 0 or last <= 0:
		return false
	first = 0
	for row in sim.history_reel():
		lines_by_year[int(row[0])] = row[1]
		# The valley's own past can run deeper than the world's (300 years of it in a world of
		# 200): start where the record starts.
		first = mini(first, int(row[0]))
	base = sim.legends_map(first - 1)
	base_big = Image.create_from_data(size_v, size_v, false, Image.FORMAT_RGB8, base)
	base_big.resize(size_v * SCALE, size_v * SCALE, Image.INTERPOLATE_NEAREST)
	length = length_for(last - first)
	_build()
	_show(first)
	return true

func _build() -> void:
	# The parent is not a Control, so anchors have nothing to fill: follow the window instead.
	if is_inside_tree():
		size = get_viewport_rect().size
		get_viewport().size_changed.connect(func(): size = get_viewport_rect().size)
	mouse_filter = Control.MOUSE_FILTER_STOP
	var bg := ColorRect.new()
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	bg.color = Color("101c23")
	add_child(bg)
	var margin := MarginContainer.new()
	margin.set_anchors_preset(Control.PRESET_FULL_RECT)
	for side in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 28)
	add_child(margin)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	margin.add_child(column)
	var title := Label.new()
	title.text = "The world before the portal"
	title.add_theme_font_size_override("font_size", 26)
	title.add_theme_color_override("font_color", Color("ffdfaa"))
	column.add_child(title)
	year_l = Label.new()
	year_l.add_theme_font_size_override("font_size", 18)
	year_l.add_theme_color_override("font_color", Color(0.85, 0.82, 0.7))
	column.add_child(year_l)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 20)
	row.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(row)
	map_rect = TextureRect.new()
	map_rect.custom_minimum_size = Vector2(500, 500)
	map_rect.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT
	map_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	row.add_child(map_rect)
	feed_l = RichTextLabel.new()
	feed_l.bbcode_enabled = true
	feed_l.scroll_active = false
	feed_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	feed_l.add_theme_font_size_override("normal_font_size", 14)
	feed_l.add_theme_color_override("default_color", Color(0.78, 0.81, 0.86))
	row.add_child(feed_l)
	hint_l = Label.new()
	hint_l.add_theme_color_override("font_color", Color(0.6, 0.64, 0.7))
	timeline = ProgressBar.new()
	timeline.custom_minimum_size.y = 8
	timeline.show_percentage = false
	timeline.max_value = last-first
	var fill := StyleBoxFlat.new()
	fill.bg_color = Color("edc488")
	timeline.add_theme_stylebox_override("fill",fill)
	timeline.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_child(timeline)
	var actions := HBoxContainer.new()
	column.add_child(actions)
	hint_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hint_l.text = "The white mark shows the arrival region. Coloured sites are settlements. Dark sites are ruins."
	actions.add_child(hint_l)
	skip = Button.new()
	skip.text = "Skip to arrival"
	skip.custom_minimum_size = Vector2(210,44)
	skip.pressed.connect(_hurry_or_enter)
	actions.add_child(skip)

func _process(d: float) -> void:
	if done or sim == null:
		return
	if building:
		_read_progress()
		return
	elapsed += d
	var y := year_at(elapsed, length, first, last)
	if y != shown_year:
		_show(y)
	if y >= last:
		_end()

## Show the map at `year`, with every year's lines from the last shown up to it.
func _show(year: int) -> void:
	map_rect.texture = ImageTexture.create_from_image(picture(sim.legends_map(year)))
	for y in range(shown_year + 1, year + 1):
		for l in lines_by_year.get(y, PackedStringArray()):
			feed.append("[color=#8c8c8c]%d[/color]  %s" % [last - y + 1, l])
	while feed.size() > FEED:
		feed.pop_front()
	feed_l.text = "\n".join(feed)
	shown_year = year
	timeline.value = year - first
	year_l.text = "The world %s: %d settlements, %d in ruins" % [when(year, last), living, ruins]

## The map of a year drawn large: the country, and every settlement of that year (what differs
## from the empty country) as a block in its colour; counts the living and the ruined.
func picture(bytes: PackedByteArray) -> Image:
	var img: Image = base_big.duplicate()
	living = 0
	ruins = 0
	var half := DOT / 2
	for i in size_v * size_v:
		var k := i * 3
		if bytes[k] == base[k] and bytes[k + 1] == base[k + 1] and bytes[k + 2] == base[k + 2]:
			continue
		var c := Color8(bytes[k], bytes[k + 1], bytes[k + 2])
		if c == RUIN:
			ruins += 1
		else:
			living += 1
		var x := (i % size_v) * SCALE + SCALE / 2 - half
		var y := (i / size_v) * SCALE + SCALE / 2 - half
		img.fill_rect(Rect2i(x, y, DOT, DOT).intersection(Rect2i(0, 0, size_v * SCALE, size_v * SCALE)), c)
	return img

func _end() -> void:
	if done or building:
		return
	_show(last)
	done = true
	year_l.text = "The world as it stands in the year before the portal: %d settlements, %d in ruins" % [living, ruins]
	hint_l.text = "The portal is opening. You can revisit this history in Legends [L]."
	skip.text = "Enter the region"

func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseButton and e.pressed and e.button_index==MOUSE_BUTTON_LEFT:
		accept_event()
		_hurry_or_enter()

func _unhandled_input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and not e.echo and e.keycode not in [KEY_TAB, KEY_SHIFT, KEY_CTRL, KEY_ALT, KEY_META]:
		get_viewport().set_input_as_handled()
		_hurry_or_enter()

## Input cannot finish a live build. Only a recorded review can seek.
func _hurry_or_enter() -> void:
	if entered:
		return
	if not done:
		if not building:
			_end()
		return
	entered = true
	finished.emit()
