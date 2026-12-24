extends Control

## The new-game wizard: who watches, the territory and how deep its past runs, the three of ten
## who came through together, and what they hold in common. Then Begin.
##
## Every choice is made before the world exists, because each shapes what is simulated: the
## deity watches the territory's past as it watches the living territory, the depth sets how many
## years of it run, the character steers generation. Nothing here invents history. The cards
## are generated from the seed and this session's reroll counters, so "roll until you like
## them" is honest: a different draw, not a lie about who they are.

signal confirmed(setup: Dictionary)

const COUNT := 10
const STARTING := 3
const CrossingArt := preload("res://scripts/crossing_art.gd")
const PAGES := ["Opening", "Arrival region", "Peoples", "Travellers", "Beliefs", "Review"]
const RARITIES := ["common", "uncommon", "rare", "legendary"]
const TerritoryPreview := preload("res://scripts/territory_preview.gd")
const Rules := preload("res://scripts/rules.gd")
## The seeds a New game rolls from: what the territory spin box can show.
const SEED_MAX := 999999

var sim = null
var seed_v: int = 1
var rerolls: Array = []
var chosen: Array = []
var deity := "steady"
var history_years := 150
var enhanced := false
var lifepaths := true
var premise := "missing_seven"
## The region of the world map the territory is (-1: the one the seed would choose), and the
## world's age in years before the portal (M3).
var region_v := -1
var realm_years := 500
var ancient_years := 5000
const Atlas := preload("res://scripts/atlas.gd")
var world_rect: Atlas
var survey: Label
var world_note: Label
var atlas_data := PackedByteArray()
var world_size := 0
var world_seed := -1
var use_character := false
var character := PackedFloat32Array([0.0, 0.0, 0.0])
## topic key -> -1, 0 or 1
var held := {}
## The world's peoples (P5): species keys left out, rarity overrides (key -> rarity), and how
## many peoples the world draws.
var excluded := {}
var rarities := {}
var peoples_count := [4, 7]
var generated := "some"
var peoples_list: VBoxContainer
var page := 0

var title_l: Label
var steps_l: HBoxContainer
var progress: Label
var quick: Button
var page_scroll: ScrollContainer
var previous_page := 0
var swapping := -1
var selected_traveller := 0
var selected_tab := 0
var sheet
var portrait_assets = preload("res://scripts/assets.gd").new()
var party_controls := []
var body: VBoxContainer
var status: Label
var back_button: Button
var next_button: Button
var cards_root: VBoxContainer
var preview_rect: TextureRect
var preview_lines: Label
## The territory pictures made this New game (#560), by seed, region and character, so going back
## to the territory page or back to a place shows its picture at once: key -> {texture, lines}.
var preview_cache := {}
## The picture the page is waiting for ("" when none): it is made on a thread of its own and
## collected in _process.
var preview_waiting := ""
var preview_art
## The three character sliders on the territory page, so a new seed can move their thumbs.
var sliders: Array = []
var slider_dragging := false

func _ready() -> void:
	if body != null:
		return
	# The parent is not a Control, so anchors have nothing to fill: follow the window instead.
	size = get_viewport_rect().size
	get_viewport().size_changed.connect(func(): size = get_viewport_rect().size)
	# A chosen toggle (the depth of the past, a view held in common) must read as chosen.
	var t := Theme.new()
	var on := StyleBoxFlat.new()
	on.bg_color = Color(0.17, 0.25, 0.36)
	on.border_color = Color(0.55, 0.72, 0.95)
	on.set_border_width_all(1)
	on.content_margin_left = 8; on.content_margin_right = 8
	on.content_margin_top = 4; on.content_margin_bottom = 4
	t.set_stylebox("pressed", "Button", on)
	t.set_stylebox("hover_pressed", "Button", on)
	for state in ["normal","hover","focus"]:
		var style := StyleBoxFlat.new()
		style.bg_color = Color("1e3640") if state == "normal" else Color("305057")
		if state == "focus":
			style.bg_color = Color.TRANSPARENT
			style.border_color = Color("e6c682")
			style.set_border_width_all(2)
		style.set_corner_radius_all(4)
		style.content_margin_left = 9
		style.content_margin_right = 9
		style.content_margin_top = 5
		style.content_margin_bottom = 5
		t.set_stylebox(state,"Button",style)
	on.bg_color = Color("305557")
	on.border_color = Color("ddbf80")
	theme = t
	var bg := ColorRect.new()
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	bg.color = Color("101c23")
	add_child(bg)

	var margin := MarginContainer.new()
	margin.set_anchors_preset(Control.PRESET_FULL_RECT)
	for side in ["left", "right"]:
		margin.add_theme_constant_override("margin_" + side, 28)
	for side in ["top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 22)
	add_child(margin)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	margin.add_child(column)

	var header := HBoxContainer.new()
	column.add_child(header)
	title_l = Label.new()
	title_l.text = "O S T R O G"
	title_l.add_theme_font_size_override("font_size", 24)
	title_l.add_theme_color_override("font_color", Color("f6e3bd"))
	title_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title_l)
	progress = Label.new()
	progress.add_theme_color_override("font_color",Color("a5c8ca"))
	header.add_child(progress)
	steps_l = HBoxContainer.new()
	column.add_child(steps_l)
	for i in PAGES.size():
		var step := Button.new()
		step.text = "%02d     %s" % [i+1,PAGES[i]]
		step.toggle_mode = true
		step.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		step.custom_minimum_size.y = 39
		step.pressed.connect(func(): goto(i))
		steps_l.add_child(step)

	var scroll := ScrollContainer.new()
	page_scroll = scroll
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.follow_focus = true
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	column.add_child(scroll)
	body = VBoxContainer.new()
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", 10)
	scroll.add_child(body)

	var actions := HBoxContainer.new()
	column.add_child(actions)
	back_button = Button.new()
	back_button.text = "Back"
	back_button.custom_minimum_size = Vector2(115,44)
	back_button.pressed.connect(func(): goto(previous_page if page == 5 else page-1))
	actions.add_child(back_button)
	next_button = Button.new()
	next_button.pressed.connect(_next)
	next_button.custom_minimum_size = Vector2(232,44)
	_primary(next_button)
	status = Label.new()
	status.add_theme_color_override("font_color", Color(0.75, 0.79, 0.85))
	status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	actions.add_child(status)
	quick = Button.new()
	quick.custom_minimum_size = Vector2(190,44)
	quick.text = "Review current choices"
	quick.tooltip_text = "Skip the remaining steps. You can still change anything before the crossing."
	quick.pressed.connect(func(): goto(5))
	actions.add_child(quick)
	actions.add_child(next_button)

func _primary(b: Button) -> void:
	for key in ["normal","hover","pressed"]:
		var bg := StyleBoxFlat.new()
		bg.bg_color = Color("efd099") if key=="normal" else Color("ffe4ac")
		bg.set_corner_radius_all(5)
		b.add_theme_stylebox_override(key,bg)
		b.add_theme_color_override("font_"+key+"_color",Color("10242b"))
	b.add_theme_color_override("font_color",Color("10242b"))
	b.add_theme_color_override("font_focus_color",Color("10242b"))

## A New game. Without a seed (p_seed < 0) the territory is a fresh random one each time (#559);
## going back and forth through the pages keeps it, and the place chosen on the world map.
func start(p_sim, p_seed: int = -1) -> void:
	sim = p_sim
	# FIXLOG 2026-11-02 (#559): a New game rolls its own territory unless one was asked for.
	seed_v = p_seed if p_seed >= 0 else roll_seed()
	region_v = -1
	world_seed = -1
	preview_cache = {}
	preview_waiting = ""
	if preview_art == null:
		preview_art = TerritoryPreview.new()
	rerolls.resize(COUNT)
	rerolls.fill(0)
	chosen = [0, 1, 2]
	for t in sim.ideology_topics():
		held[String(t["key"])] = 0
	_ready()
	goto(0)

## The recovery message stays visible while navigating the wizard.
func show_warning(text: String) -> void:
	var label := _para(text, Color(0.95, 0.6, 0.5))
	var column := steps_l.get_parent()
	column.add_child(label)
	column.move_child(label, steps_l.get_index() + 1)

## A fresh random seed for a New game (#559).
static func roll_seed() -> int:
	var rng := RandomNumberGenerator.new()
	rng.randomize()
	return rng.randi_range(0, SEED_MAX)

func goto(p: int) -> void:
	var old := page
	page = clampi(p,0,PAGES.size()-1)
	if old != 5 and page == 5:
		previous_page = old
	if page != old:
		page_scroll.scroll_vertical = 0
		swapping = -1
	if is_instance_valid(sheet):
		selected_tab = sheet.tab
		sheet = null
	for c in body.get_children():
		body.remove_child(c)
		c.queue_free()
	cards_root = null
	preview_rect = null
	world_rect = null
	world_note = null
	sliders = []
	progress.text = "WORLD SETUP     /     %d OF %d" % [page+1, PAGES.size()]
	for i in PAGES.size():
		var step := steps_l.get_child(i) as Button
		step.set_pressed_no_signal(i==page)
		step.add_theme_color_override("font_pressed_color", Color("ffdda2"))
	back_button.visible = page > 0
	quick.visible = page < 4 and swapping < 0
	next_button.text = "Begin the crossing" if page == 5 else "Next    ·    "+PAGES[page+1]
	status.text = ""
	match page:
		0: _deity_page()
		1: _territory_page()
		2: _peoples_page()
		3: _party_page()
		4: _held_page()
		5: _summary_page()
	_validate()

func _next() -> void:
	if page == PAGES.size() - 1:
		_begin()
	else:
		goto(page + 1)

func _validate() -> void:
	var ok := true
	status.remove_theme_color_override("font_color")
	status.add_theme_color_override("font_color", Color(0.75, 0.79, 0.85))
	if page == 3:
		ok = chosen.size() == STARTING
		status.text = "%d of 3 selected   ·   Choose a traveller to replace one of the three." % chosen.size() if chosen.size()==3 else "%d of 3 selected   ·   Choose %d more." % [chosen.size(), 3-chosen.size()]
		if swapping >= 0:
			ok = false
			status.text = "Choose a highlighted traveller to replace, or cancel the swap."
	# A world nobody could live in cannot begin (#147, set AF step 3): say so before Begin.
	if page == 0:
		status.text = "Keep the defaults and review, or choose where the three arrive."
	if page == 5 and chosen.size() != STARTING:
		ok = false
		status.text = "Select three people on the Travellers page before beginning."
	if page == PAGES.size() - 1 and sim.peoples_preview(seed_v, _peoples_setup()).is_empty():
		ok = false
		status.text = "Open Peoples and include at least one kind that lives above ground."
		status.add_theme_color_override("font_color", Color(0.95, 0.6, 0.5))
	next_button.disabled = not ok

func _para(text: String, colour := Color(0.82, 0.85, 0.9), size := 14) -> Label:
	var l := Label.new()
	l.text = text
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.custom_minimum_size = Vector2(560, 0)
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", colour)
	return l

func _panel(selected: bool) -> PanelContainer:
	var p := PanelContainer.new()
	var bg := StyleBoxFlat.new()
	bg.set_border_width_all(2 if selected else 1)
	bg.set_corner_radius_all(7)
	bg.bg_color = Color("193943") if selected else Color("142832")
	bg.border_color = Color("e7c58b") if selected else Color("30505c")
	bg.content_margin_left = 12; bg.content_margin_right = 12
	bg.content_margin_top = 10; bg.content_margin_bottom = 10
	p.add_theme_stylebox_override("panel", bg)
	return p

# --- Who watches ------------------------------------------------------------------------------

func _deity_page() -> void:
	var opening := OptionButton.new()
	opening.name = "OpeningScenario"
	opening.add_item("The Missing Seven")
	opening.add_item("Classic arrival")
	opening.select(0 if premise == "missing_seven" else 1)
	opening.accessibility_name = "Opening scenario"
	opening.custom_minimum_size.y = 290
	opening.tooltip_text = "Change opening scenario"
	opening.add_theme_color_override("font_color",Color.TRANSPARENT)
	body.add_child(opening)
	var art := CrossingArt.new()
	opening.add_child(art)
	art.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var content := VBoxContainer.new()
	art.add_child(content)
	content.position = Vector2(36,30)
	content.add_theme_constant_override("separation",10)
	content.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var category := _para("OPENING SCENARIO       /       CHANGE  ▾",Color("a7dedd"),15)
	var heading := _para("",Color("ffe7b6"),44)
	var story := _para("",Color("ebf1ee"),19)
	var guide := _para("Follow their choices, hear their stories and see what they build.", Color("acd3d2"),16)
	for line in [category,heading,story,guide]:
		line.custom_minimum_size.x = 650
		line.mouse_filter = Control.MOUSE_FILTER_IGNORE
		content.add_child(line)
	var choose_opening := func(index: int):
		premise = "missing_seven" if index == 0 else "classic"
		heading.text = opening.get_item_text(index)
		story.text = "Ten stepped through the portal. Three reached the stone together. What happened to the other seven? Each survivor decides when to search and whom to believe." if index==0 else "Three travellers reach the stone together. The others are scattered across the land. A chance meeting or a rumour may bring them back together."
	opening.item_selected.connect(choose_opening)
	choose_opening.call(opening.selected)
	opening.mouse_entered.connect(func(): category.add_theme_color_override("font_color",Color("ffdc94")))
	opening.mouse_exited.connect(func(): category.add_theme_color_override("font_color",Color("a7dedd")))
	body.add_child(_para("Who watches this world?", Color("ffe3ad"),22))
	body.add_child(_para("The watcher shapes the territory's history and weather. The people make their own decisions.",Color("b6cfd1"),16))
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	body.add_child(row)
	for d in sim.deities():
		var key := String(d["key"])
		var card := _panel(key == deity)
		card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		card.custom_minimum_size = Vector2(300, 172)
		var col := VBoxContainer.new()
		card.add_child(col)
		var n := Label.new()
		n.text = "%s, %s" % [d["name"], d["title"]]
		n.add_theme_font_size_override("font_size", 18)
		col.add_child(n)
		var a := _para(String(d["about"]), Color("c2d4da"), 15)
		a.custom_minimum_size = Vector2(276, 0)
		a.size_flags_vertical = Control.SIZE_EXPAND_FILL
		col.add_child(a)
		var pick := Button.new()
		pick.text = "✓  Selected" if key == deity else "Choose " + String(d["name"])
		pick.add_theme_color_override("font_disabled_color",Color("f8d89c"))
		pick.disabled = key == deity
		pick.pressed.connect(func(): deity = key; goto(0))
		col.add_child(pick)
		row.add_child(card)

# --- The territory -------------------------------------------------------------------------------

func _territory_page() -> void:
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 18)
	body.add_child(top)
	var left := VBoxContainer.new()
	left.custom_minimum_size = Vector2(365, 0)
	top.add_child(left)

	var seed_row := HBoxContainer.new()
	left.add_child(seed_row)
	var sl := Label.new()
	sl.text = "World seed"
	seed_row.add_child(sl)
	var spin := SpinBox.new()
	spin.min_value = 0
	spin.max_value = SEED_MAX
	spin.value = seed_v
	spin.value_changed.connect(func(v): _set_seed(int(v)))
	seed_row.add_child(spin)
	var another := Button.new()
	another.text = "Another world"
	another.pressed.connect(func(): _set_seed((seed_v * 7919 + 104729) % 1000000); goto(1))
	seed_row.add_child(another)

	var own := CheckBox.new()
	own.text = "Shape the land myself"
	own.button_pressed = use_character
	own.toggled.connect(func(on): _shape_myself(on))
	left.add_child(own)
	var axes := [["Dry", "Wet"], ["Cold", "Mild"], ["Soft", "Stony"]]
	var seed_char := seed_character()
	for k in 3:
		var r := HBoxContainer.new()
		left.add_child(r)
		var lo := Label.new()
		lo.text = axes[k][0]
		lo.custom_minimum_size = Vector2(44, 0)
		r.add_child(lo)
		var s := HSlider.new()
		s.min_value = -1.0
		s.max_value = 1.0
		s.step = 0.1
		s.value = character[k] if use_character else seed_char[k]
		s.custom_minimum_size = Vector2(170, 0)
		s.editable = use_character
		# value_changed covers keys, wheel and clicks as well as drags; while the mouse is
		# dragging, the preview waits for the release instead of generating a world per pixel.
		s.value_changed.connect(func(v):
			character[k] = v
			if not slider_dragging:
				_refresh_preview())
		s.drag_started.connect(func(): slider_dragging = true)
		s.drag_ended.connect(func(_changed): slider_dragging = false; _refresh_preview())
		sliders.append(s)
		r.add_child(s)
		var hi := Label.new()
		hi.text = axes[k][1]
		r.add_child(hi)

	left.add_child(_para("How deep the territory's past runs", Color(0.9, 0.9, 0.92), 14))
	var depth_row := HBoxContainer.new()
	left.add_child(depth_row)
	var group := ButtonGroup.new()
	for y in sim.history_choices():
		var b := Button.new()
		b.text = "none" if y == 0 else "%d years" % y
		b.toggle_mode = true
		b.button_group = group
		b.button_pressed = int(y) == history_years
		b.pressed.connect(func(): history_years = int(y); goto(1))
		depth_row.add_child(b)
	var depth_note := {
		0: "No recent hamlets or graves. Earlier works may still survive.",
		50: "A generation or two of hamlets; their ruins are still standing.",
		150: "Several lifetimes: hamlets founded, burned, emptied and settled again.",
		300: "Centuries: old foundations under newer ones, stone ruins, long-dead names.",
	}
	left.add_child(_para(String(depth_note.get(history_years, "")), Color(0.72, 0.76, 0.82), 12))

	left.add_child(_para("Annual world chronicles", Color(0.9, 0.9, 0.92), 14))
	var age_row := HBoxContainer.new()
	left.add_child(age_row)
	var age_group := ButtonGroup.new()
	for y in sim.realm_year_choices():
		var b := Button.new()
		b.text = "%d years" % y
		b.toggle_mode = true
		b.button_group = age_group
		b.button_pressed = int(y) == realm_years
		b.pressed.connect(func(): realm_years = int(y); goto(1))
		age_row.add_child(b)
	left.add_child(_para("Earlier ages before the annual chronicles",Color("efce8a"),14))
	var depth := OptionButton.new()
	depth.name = "EarlierAges"
	for n in [0,100,500,1000,5000,10000,50000,100000]:
		depth.add_item("None" if n==0 else "%d years" % n,n)
		if n==ancient_years:
			depth.select(depth.item_count-1)
	depth.item_selected.connect(func(idx): ancient_years = depth.get_item_id(idx))
	left.add_child(depth)
	var key := GridContainer.new()
	key.columns = 2
	key.add_theme_constant_override("h_separation",22)
	key.add_theme_constant_override("v_separation",9)
	var gap := Control.new()
	gap.custom_minimum_size.y = 9
	left.add_child(gap)
	left.add_child(_para("TERRAIN",Color("efce8a"),16))
	left.add_child(key)
	for entry in [["Sea",0],["Lake",1],["Ice",2],["Tundra",3],["Taiga",4],["Forest",5],["Grassland",6],["Steppe",7],["Desert",8],["Savanna",9],["Rainforest",10],["Swamp",11],["Mountain",12],["River",-1]]:
		var cell := HBoxContainer.new()
		key.add_child(cell)
		var chip := ColorRect.new()
		chip.custom_minimum_size = Vector2(21,13)
		chip.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		chip.color = Color(Atlas.PALETTE[entry[1]]) if entry[1]>=0 else Color("60c6d4")
		cell.add_child(chip)
		var caption := _para("  "+entry[0],Color("cedeD9"),14)
		caption.custom_minimum_size.x = 110
		cell.add_child(caption)
	for c in left.get_children():
		if c is Label:
			c.custom_minimum_size.x = 340
	var center := VBoxContainer.new()
	top.add_child(center)
	var bar := HBoxContainer.new()
	center.add_child(bar)
	var amber := Color("f3ce8b")
	bar.add_child(_para("WORLD ATLAS",amber,17))
	bar.get_child(0).custom_minimum_size.x = 150
	bar.get_child(0).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var filter := CheckButton.new()
	filter.text = "Show habitable land"
	filter.toggled.connect(func(on): world_rect.shading = on; world_rect.queue_redraw())
	bar.add_child(filter)
	var reset := Button.new()
	reset.text = "Fit world"
	reset.pressed.connect(func(): world_rect.reset_view())
	bar.add_child(reset)
	world_rect = Atlas.new()
	world_rect.picked.connect(choose_region)
	world_rect.surveyed.connect(_survey)
	center.add_child(world_rect)
	center.add_child(_para("Click to settle     ·     Scroll to zoom     ·     Right-drag to pan", Color("acc7c6"),14))
	survey = _para("",Color("efdab7"),14)
	center.add_child(survey)


	var right := VBoxContainer.new()
	top.add_child(right)
	right.custom_minimum_size.x = 430
	right.add_child(_para("ARRIVAL REGION",amber,17))
	world_note = _para("", Color("c5dcda"), 15)
	world_note.custom_minimum_size.x = 430
	right.get_child(0).custom_minimum_size.x = 430
	right.add_child(world_note)
	_draw_world()
	preview_rect = TextureRect.new()
	preview_rect.custom_minimum_size = Vector2(430, 430)
	preview_rect.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	preview_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT
	preview_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	right.add_child(preview_rect)
	preview_lines = _para("", Color(0.75, 0.79, 0.85), 12)
	preview_lines.custom_minimum_size = Vector2(384, 0)
	right.add_child(preview_lines)
	_refresh_preview()

## The world map with the territory's region marked.
func _draw_world() -> void:
	if world_rect == null:
		return
	if world_seed != seed_v:
		var wp: Dictionary = sim.world_preview(seed_v)
		atlas_data = wp["atlas"]
		world_size = int(wp["size"])
		world_seed = seed_v
		if region_v < 0:
			region_v = int(wp["region"])
	if world_size <= 0:
		return
	world_rect.chart(seed_v, world_size, atlas_data, region_v)
	var info: Dictionary = sim.region_info(seed_v, region_v)
	if info.has("lines"):
		world_note.text = "\n".join(info["lines"])

## The chosen place on the world map: a white centre in a dark ring with a thin white edge, so
## one part of it stands out on every ground, from ice to ocean. Sized to the map (a 192-region
## map gets a mark 11 regions across in the legacy legend). The centre may be
## coloured (the Legends map's marks for those away, #562).
## FIXLOG 2026-11-02 (#564): it was a 3x3 white square, lost on snow and ice.
static func mark_place(img: Image, x: int, y: int, centre := Color(1, 1, 1)) -> void:
	var n := img.get_width()
	var inner := maxi(1, n / 96)
	var ring := inner + maxi(2, n / 96)
	var edge := ring + 1
	for dy in range(-edge, edge + 1):
		for dx in range(-edge, edge + 1):
			var px := x + dx
			var py := y + dy
			if px < 0 or py < 0 or px >= n or py >= img.get_height():
				continue
			var d := sqrt(float(dx * dx + dy * dy))
			if d <= inner + 0.5:
				img.set_pixel(px, py, centre)
			elif d <= ring + 0.5:
				img.set_pixel(px, py, Color(0.05, 0.05, 0.07))
			elif d <= edge + 0.5:
				img.set_pixel(px, py, Color(1, 1, 1))

func _survey(r: int) -> void:
	if not is_instance_valid(survey):
		return
	if r < 0:
		survey.text = ""
		return
	var info: Dictionary = sim.region_info(seed_v, r)
	survey.text = "%d, %d    ·    " % [r % world_size, r / world_size] + "  ".join(info.get("lines", []))

## Put the territory at region r of the world map, if people could live there; else say why and
## keep the place chosen before. True when it moved.
func choose_region(r: int) -> bool:
	var info: Dictionary = sim.region_info(seed_v, r)
	if not bool(info.get("habitable", false)):
		if is_instance_valid(survey):
			survey.text = "People cannot settle here. The gold pin still marks your region."
		return false
	region_v = r
	_draw_world()
	_refresh_preview()
	return true

func _shape_myself(on: bool) -> void:
	use_character = on
	if on:
		# Start from the territory the seed made, so the sliders move it rather than replace it.
		character = seed_character()
	goto(1)

## The character the seed would give, for the sliders when the player has not shaped it: the
## chosen region's climate, which needs no territory generated.
func seed_character() -> PackedFloat32Array:
	return sim.territory_character(seed_v, PackedFloat32Array(), region_v)["character"]

func _chosen_character() -> PackedFloat32Array:
	return character if use_character else PackedFloat32Array()

func _set_seed(s: int) -> void:
	if s == seed_v:
		return
	seed_v = s
	# A new territory means new people came through it, in a new world.
	rerolls.fill(0)
	region_v = -1
	_draw_world()
	_refresh_preview()

func _preview_key() -> String:
	return "%d|%d|%s" % [seed_v, region_v, str(_chosen_character()) if use_character else "-"]

## FIXLOG 2026-11-02 (#560): the picture is the generated territory, made off the main thread.
## Show the picture of the territory as now chosen: at once if it was made earlier in this New
## game, else ask for it and show it when _process collects it.
func _refresh_preview() -> void:
	if preview_rect == null:
		return
	if not use_character:
		# The seed's own character: keep the (locked) thumbs on it when the seed changes.
		var seed_char := seed_character()
		for k in sliders.size():
			sliders[k].set_value_no_signal(seed_char[k])
	var key := _preview_key()
	if preview_cache.has(key):
		preview_waiting = ""
		_show_preview(preview_cache[key])
		return
	preview_waiting = key
	if sim.territory_preview_begin(seed_v, _chosen_character(), region_v):
		_collect_preview()
		return
	preview_lines.text = "Drawing the land..."
	set_process(true)

func _process(_d: float) -> void:
	if preview_waiting == "":
		set_process(false)
		return
	_collect_preview()

## Whether the page still waits for its picture (the wizard shot waits on it).
func preview_pending() -> bool:
	return preview_waiting != ""

func _collect_preview() -> void:
	var p: Dictionary = sim.territory_preview_take(seed_v, _chosen_character(), region_v)
	if p.is_empty():
		return
	var entry := {
		"texture": ImageTexture.create_from_image(preview_art.relief(p)),
		# In a player's words, not the describe command's (Rules.territory_note, FIXLOG 2026-11-14).
		"lines": Rules.territory_note(Array(p["lines"]), str(p.get("label", ""))) + "\nThe red mark is where the portal opens.",
	}
	preview_cache[preview_waiting] = entry
	preview_waiting = ""
	set_process(false)
	_show_preview(entry)

func _show_preview(entry: Dictionary) -> void:
	if preview_rect == null:
		return
	preview_rect.texture = entry["texture"]
	preview_lines.text = entry["lines"]

# --- Who came through -------------------------------------------------------------------------

func _party_page() -> void:
	var header := HBoxContainer.new()
	body.add_child(header)
	var guide := _para("Select a name to compare the ten. Three will reach the stone together.",Color("b7cfd4"),17)
	guide.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(guide)
	var shuffle := Button.new()
	shuffle.text = "Reroll all ten"
	shuffle.pressed.connect(func():
		for i in COUNT:
			rerolls[i] += 1
		swapping = -1
		goto(3))
	header.add_child(shuffle)
	var layout := HBoxContainer.new()
	layout.add_theme_constant_override("separation",18)
	body.add_child(layout)
	cards_root = VBoxContainer.new()
	cards_root.custom_minimum_size = Vector2(360,0)
	cards_root.add_theme_constant_override("separation",5)
	layout.add_child(cards_root)
	var cards: Array = sim.survivor_cards(seed_v,PackedInt64Array(rerolls))
	var current: Dictionary = cards[selected_traveller]
	var family := []
	party_controls.clear()
	for card in cards:
		var index := int(card.index)
		if index != selected_traveller and card.household == current.household:
			family.append(card.name)
		var row := HBoxContainer.new()
		cards_root.add_child(row)
		var portrait := preload("res://scripts/portrait.gd").new()
		portrait.assets = portrait_assets
		portrait.extent = Vector2(51,51)
		row.add_child(portrait)
		portrait.show_person(Array(card.figure),{})
		var select := Button.new()
		select.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		select.text = ("✓   " if index in chosen else "     ") + String(card.name)
		select.alignment = HORIZONTAL_ALIGNMENT_LEFT
		select.toggle_mode = true
		select.button_pressed = index == selected_traveller
		select.tooltip_text = "   ·   ".join(card.skills)
		if index in chosen:
			select.add_theme_color_override("font_color",Color("ffda94"))
		select.pressed.connect(func():
			selected_traveller = index
			goto(3))
		row.add_child(select)
		var pick := Button.new()
		pick.text = "Remove" if index in chosen else ("Swap in" if chosen.size()==STARTING else "Choose")
		if swapping >= 0:
			pick.text = "Replace" if index in chosen else ("Cancel" if index==swapping else "Swap in")
		pick.custom_minimum_size.x = 92
		pick.pressed.connect(func():
			selected_traveller = swapping if swapping >= 0 and index in chosen else index
			_toggle(index))
		row.add_child(pick)
		party_controls.append(pick)
	var profile := _panel(false)
	profile.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	layout.add_child(profile)
	var inner := VBoxContainer.new()
	profile.add_child(inner)
	sheet = preload("res://scripts/character_sheet.gd").new()
	sheet.size_flags_vertical = Control.SIZE_EXPAND_FILL
	inner.add_child(sheet)
	sheet.display(current,Array(current.figure),{},{},portrait_assets,selected_tab,family)
	var foot := HBoxContainer.new()
	inner.add_child(foot)
	var picked := _para("One of the three arrivals" if selected_traveller in chosen else "Travelling separately",Color("a4d4cc"),16)
	picked.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	foot.add_child(picked)
	var roll := Button.new()
	roll.text = "Reroll " + String(current.name)
	roll.pressed.connect(func():
		rerolls[selected_traveller] += 1
		swapping = -1
		goto(3))
	foot.add_child(roll)

func _toggle(i: int) -> void:
	if chosen.has(i):
		chosen.erase(i)
		if swapping >= 0:
			chosen.append(swapping)
			swapping = -1
	elif chosen.size() < STARTING:
		chosen.append(i)
	else:
		swapping = -1 if swapping == i else i
		goto(3)
		return
	goto(3)

# --- What they hold in common -----------------------------------------------------------------

func _held_page() -> void:
	body.add_child(_para("Each of them arrives with beliefs their own life taught them. If the " \
		+ "three hold something in common, it joins what each one already believes; it does not " \
		+ "replace it, and hard experience can still turn them. Leave a row at \"each their own\" " \
		+ "to let their lives decide."))
	var grid := GridContainer.new()
	grid.columns = 4
	grid.add_theme_constant_override("h_separation", 8)
	grid.add_theme_constant_override("v_separation", 6)
	body.add_child(grid)
	for t in sim.ideology_topics():
		var key := String(t["key"])
		var name_l := Label.new()
		name_l.text = key.capitalize()
		name_l.custom_minimum_size = Vector2(90, 0)
		grid.add_child(name_l)
		var group := ButtonGroup.new()
		for opt in [[-1, String(t["against"])], [0, "each their own"], [1, String(t["for"])]]:
			var b := Button.new()
			b.text = opt[1]
			b.toggle_mode = true
			b.button_group = group
			b.button_pressed = int(held[key]) == int(opt[0])
			var v: int = int(opt[0])
			b.pressed.connect(func(): held[key] = v)
			grid.add_child(b)

# --- The peoples ------------------------------------------------------------------------------

func _peoples_page() -> void:
	body.add_child(_para("The world beyond the territory is lived in by peoples of several kinds. " \
		+ "Choose which kinds there can be and how rare each is. Rarity sets how a kind starts, not " \
		+ "how it ends: a rare people has no land of its own and lives as households among others; " \
		+ "a legendary one's land fails it over the centuries. The world's history decides the rest."))
	var row := HBoxContainer.new()
	row.add_child(_para("Peoples in the world:", Color(0.82, 0.85, 0.9), 14))
	for k in 2:
		var sb := SpinBox.new()
		sb.min_value = 1
		sb.max_value = 16
		sb.value = peoples_count[k]
		sb.value_changed.connect(func(v): peoples_count[k] = int(v); _peoples_changed())
		row.add_child(sb)
		if k == 0:
			var to := Label.new()
			to.text = "to"
			row.add_child(to)
	var gen := OptionButton.new()
	for g in ["off", "some", "many"]:
		gen.add_item("kinds of its own: %s" % g)
	gen.selected = ["off", "some", "many"].find(generated)
	gen.item_selected.connect(func(i): generated = ["off", "some", "many"][i]; _peoples_changed())
	row.add_child(gen)
	body.add_child(row)
	# What the seed would draw comes first, where it is seen without scrolling past twelve
	# kinds; at 720p it was cut off below the list (#199, QA 2026-10-20, C63).
	body.add_child(_para("What this seed would draw:", Color(0.9, 0.9, 0.92), 15))
	peoples_list = VBoxContainer.new()
	body.add_child(peoples_list)
	body.add_child(_para("The kinds there can be:", Color(0.9, 0.9, 0.92), 15))
	# One row per kind, each as tall as its description wraps to: the description takes the
	# row's remaining width and wraps in it, so it cannot run into the next kind's row (#199).
	var grid := VBoxContainer.new()
	grid.add_theme_constant_override("separation", 6)
	body.add_child(grid)
	for sp in sim.species_list():
		var line := HBoxContainer.new()
		line.add_theme_constant_override("separation", 10)
		grid.add_child(line)
		var key := String(sp["key"])
		var cb := CheckBox.new()
		cb.text = String(sp["plural"])
		cb.button_pressed = not excluded.get(key, false)
		cb.toggled.connect(func(on): excluded[key] = not on; _peoples_changed())
		cb.custom_minimum_size = Vector2(150, 0)
		cb.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
		line.add_child(cb)
		var ob := OptionButton.new()
		for r in RARITIES:
			ob.add_item(r)
		ob.selected = RARITIES.find(String(rarities.get(key, sp["rarity"])))
		ob.item_selected.connect(func(i): rarities[key] = RARITIES[i]; _peoples_changed())
		ob.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
		line.add_child(ob)
		var d := _para(String(sp["describe"]), Color(0.70, 0.74, 0.80), 13)
		d.custom_minimum_size = Vector2(360, 0)
		d.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		line.add_child(d)
	_peoples_changed()

func _peoples_setup() -> Dictionary:
	var ex := PackedStringArray()
	for k in excluded:
		if excluded[k]:
			ex.append(k)
	var lo := mini(int(peoples_count[0]), int(peoples_count[1]))
	return {"exclude": ex, "count": PackedInt64Array([lo, maxi(lo, int(peoples_count[1]))]), "rarity": rarities.duplicate(), "generated": generated}

func _peoples_changed() -> void:
	if peoples_list == null:
		return
	for c in peoples_list.get_children():
		c.queue_free()
	var drawn: Array = sim.peoples_preview(seed_v, _peoples_setup())
	if drawn.is_empty():
		peoples_list.add_child(_para("Nobody could live in that world: leave in at least one kind that lives above ground.", Color(0.95, 0.6, 0.5)))
		return
	for p in drawn:
		var where := " (no land of its own)" if String(p["rarity"]) == "rare" else (" (its land failing)" if String(p["rarity"]) == "legendary" else "")
		peoples_list.add_child(_para("The %s, %s %s%s" % [p["name"], p["species"], p["living"], where], Color(0.82, 0.85, 0.9), 13))

# --- Begin ------------------------------------------------------------------------------------

func _summary_page() -> void:
	var d_name := deity
	for d in sim.deities():
		if String(d["key"]) == deity:
			d_name = "%s, %s" % [d["name"], d["title"]]
	var cards: Array = sim.survivor_cards(seed_v, PackedInt64Array(rerolls))
	var common := []
	for t in sim.ideology_topics():
		var v: int = int(held[String(t["key"])])
		if v != 0:
			common.append(String(t["for"] if v > 0 else t["against"]))
	var p: Dictionary = sim.territory_character(seed_v, _chosen_character(), region_v)
	body.add_child(_para("The Missing Seven" if premise == "missing_seven" else "Classic arrival",Color("ffe4b0"),32))
	var landing := region_v if region_v >= 0 else int(sim.world_preview(seed_v)["region"])
	body.add_child(_para("World seed %d    /    Region %d    /    %s    /    Watched by %s" % [seed_v,landing,p["label"],d_name],Color("c2d8dd"),16))
	body.add_child(_para("ARRIVING TOGETHER",Color("a5dad4"),15))
	var party := HBoxContainer.new()
	party.add_theme_constant_override("separation",12)
	body.add_child(party)
	for card in cards:
		if not chosen.has(int(card["index"])):
			continue
		var panel := _panel(false)
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		party.add_child(panel)
		var line_up := HBoxContainer.new()
		panel.add_child(line_up)
		var face := preload("res://scripts/portrait.gd").new()
		face.assets = portrait_assets
		face.extent = Vector2(78,80)
		face.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		line_up.add_child(face)
		face.show_person(Array(card.figure),{})
		var details := VBoxContainer.new()
		details.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		line_up.add_child(details)
		var lines := [
			_para("%s   ·   %d years" % [card["name"],card["age"]],Color("ffe3ad"),19),
			_para(String(card["traits"]),Color("bacdd4"),15),
			_para("   /   ".join(card["skills"]),Color("abdbd5"),14)]
		for line in lines:
			line.custom_minimum_size.x = 180
			details.add_child(line)
	body.add_child(_para("Shared beliefs    /    "+("Each brings their own" if common.is_empty() else ", ".join(common)),Color("c2d8dd"),15))
	body.add_child(_para("LIFE IN THE TERRITORY",Color("a5dad4"),15))
	var initiative := CheckBox.new()
	initiative.text = "Enhanced decisions (experimental)"
	initiative.button_pressed = enhanced
	initiative.toggled.connect(func(on): enhanced = on)
	body.add_child(initiative)
	body.add_child(_para("People can initiate projects, weigh personal and shared needs, and ask each other for help. Open Why? to see what shaped a choice.", Color("b7cbd1"),15))
	var lives := CheckBox.new()
	lives.text = "Life paths"
	lives.button_pressed = lifepaths
	body.add_child(lives)
	var note := _para("",Color("b7cbd1"),15)
	body.add_child(note)
	var describe := func(on: bool):
		lifepaths = on
		note.text = "Track careers, rare classes, pregnancy and childhood." if on else "Life paths and earlier ages are off. Local history and annual chronicles still run."
		if on and ancient_years > 0:
			note.text += " Earlier ages cover %d years. People may find and study surviving records." % ancient_years
	lives.toggled.connect(describe)
	describe.call(lifepaths)
	body.add_child(_para("The world will recount %d years of annual chronicles and %d years of local history before the crossing." % [realm_years,history_years],Color("a5dad4"),15))
	status.text = "Use the tabs to edit any choice before you begin."

func setup() -> Dictionary:
	var ordered := chosen.duplicate()
	ordered.sort()
	var ideology := {}
	for k in held:
		if int(held[k]) != 0:
			ideology[k] = float(held[k]) * 0.8
	return {
		"seed": seed_v,
		"enhanced": enhanced,
		"lifepaths": lifepaths,
		"ancient_years": ancient_years if lifepaths else 0,
		"premise": premise,
		"deity": deity,
		"history_years": history_years,
		"region": region_v,
		"realm_years": realm_years,
		"character": _chosen_character(),
		"chosen": PackedInt64Array(ordered),
		"rerolls": PackedInt64Array(rerolls),
		"ideology": ideology,
		"peoples": _peoples_setup(),
	}

func _begin() -> void:
	if chosen.size()!=STARTING or (page==5 and next_button.disabled):
		return
	confirmed.emit(setup())

## The world could not be made as chosen (#147): show why, on the page it concerns, and stay.
func refused(err: String) -> void:
	if err.begins_with("peoples"):
		goto(2)
	elif err.begins_with("no deity"):
		goto(0)
	status.text = "Could not begin: %s." % err.trim_suffix(".")
	status.add_theme_color_override("font_color", Color(0.95, 0.6, 0.5))
