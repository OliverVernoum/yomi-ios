extends Control
# The empty test app: proves the engine, touch, sound and saving work on the phone.

const SAVE = "user://preview.cfg"
const COLOURS = [Color("ff5d5d"), Color("5dc8ff"), Color("ffd75d"), Color("7dff8a"), Color("d38aff")]

var launches = 0
var taps = 0
var most = 0
var fingers = {}
var save_state = ""

func _ready():
	var file = ConfigFile.new()
	var found = file.load(SAVE)
	launches = int(file.get_value("preview", "launches", 0)) + 1
	file.set_value("preview", "launches", launches)
	var saved = file.save(SAVE)
	save_state = "ok" if saved == OK and (found == OK or found == ERR_FILE_NOT_FOUND) else "ERROR %d/%d" % [found, saved]
	$Tone.stream = tone()
	print("YOMI-PREVIEW ready launches=%d save=%s engine=%s driver=%d" % [launches, save_state, Engine.get_version_info().string, OS.get_current_video_driver()])
	if "--demo" in OS.get_cmdline_args():
		demo()

# A short blip made here, so the app holds no sound files.
func tone():
	var data = PoolByteArray()
	for i in range(4410):
		data.append(int(sin(i * TAU * 660 / 44100.0) * 60 * (1 - i / 4410.0)) & 0xff)
	var sample = AudioStreamSample.new()
	sample.format = AudioStreamSample.FORMAT_8_BITS
	sample.mix_rate = 44100
	sample.data = data
	return sample

# Two pretend fingers for the simulator picture, sent the way the phone sends real ones.
func demo():
	yield(get_tree().create_timer(2), "timeout")
	for i in range(2):
		var event = InputEventScreenTouch.new()
		event.index = i
		event.pressed = true
		event.position = OS.window_size * Vector2(0.35 + 0.3 * i, 0.72)
		Input.parse_input_event(event)
	yield(get_tree().create_timer(1), "timeout")
	print("YOMI-PREVIEW demo taps=%d fingers=%d sound=%s" % [taps, fingers.size(), $Tone.playing or $Tone.get_playback_position() > 0])

func _input(event):
	if event is InputEventScreenTouch:
		if event.pressed:
			fingers[event.index] = event.position
			taps += 1
			most = int(max(most, fingers.size()))
			$Tone.play()
		else:
			fingers.erase(event.index)
	elif event is InputEventScreenDrag:
		fingers[event.index] = event.position

func _process(_delta):
	update()

func _draw():
	var font = get_font("font")
	draw_rect(Rect2(Vector2(1, 1), rect_size - Vector2(2, 2)), Color("4a4a78"), false)
	draw_set_transform(Vector2(24, 48), 0, Vector2(2, 2))
	draw_string(font, Vector2(), "YOMI PREVIEW 1")
	draw_set_transform(Vector2(), 0, Vector2.ONE)
	var safe = OS.get_window_safe_area()
	var lines = [
		"Empty test app. No game files inside.",
		"Launch number: %d   (close and reopen: it should go up)" % launches,
		"Saving: %s" % save_state,
		"Touch anywhere: a circle and a blip for each finger",
		"Taps: %d   Most fingers at once: %d" % [taps, most],
		"Screen: %d x %d   Safe area: %d, %d, %d x %d" % [OS.window_size.x, OS.window_size.y, safe.position.x, safe.position.y, safe.size.x, safe.size.y],
		"Godot %s   %d fps" % [Engine.get_version_info().string, Engine.get_frames_per_second()],
	]
	for i in lines.size():
		draw_string(font, Vector2(24, 80 + i * 18), lines[i], Color("c8c8e8"))
	for index in fingers:
		draw_arc(fingers[index], 26, 0, TAU, 40, COLOURS[index % COLOURS.size()], 3)
		draw_string(font, fingers[index] + Vector2(-3, -34), str(index + 1))
