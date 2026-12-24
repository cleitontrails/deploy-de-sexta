extends Node
## Loads a scene, saves a PNG of the root viewport and quits.
## User args: <scene_path> <output_png> [benchmark_seconds]

const WARMUP_FRAMES: int = 10


func _ready() -> void:
	var args: PackedStringArray = OS.get_cmdline_user_args()
	if args.size() < 2:
		_fail("usage: -- <scene_path> <output_png> [benchmark_seconds]")
		return
	if DisplayServer.get_name() == "headless":
		_fail("the headless display server cannot render; use tools/run_headless.sh")
		return
	var packed: PackedScene = load(args[0]) as PackedScene
	if packed == null:
		_fail("could not load scene: " + args[0])
		return
	add_child(packed.instantiate())
	await _wait_frames(WARMUP_FRAMES)

	var image: Image = get_viewport().get_texture().get_image()
	if image == null or image.is_empty():
		_fail("viewport returned an empty image")
		return
	var error: Error = image.save_png(args[1])
	if error != OK:
		_fail("could not save PNG: " + error_string(error))
		return
	print("Screenshot saved: %s (%dx%d)" % [args[1], image.get_width(), image.get_height()])

	if args.size() > 2 and args[2].to_float() > 0.0:
		await _benchmark(args[2].to_float())
	get_tree().quit(0)


func _wait_frames(count: int) -> void:
	for i: int in count:
		await RenderingServer.frame_post_draw


func _benchmark(seconds: float) -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	Engine.max_fps = 0
	await _wait_frames(WARMUP_FRAMES)
	var start: int = Time.get_ticks_usec()
	var frames: int = 0
	while Time.get_ticks_usec() - start < int(seconds * 1_000_000.0):
		await RenderingServer.frame_post_draw
		frames += 1
	var elapsed: float = float(Time.get_ticks_usec() - start) / 1_000_000.0
	print("Benchmark: %d frames in %.2f s = %.1f FPS (%.2f ms/frame)"
			% [frames, elapsed, frames / elapsed, 1000.0 * elapsed / frames])


func _fail(message: String) -> void:
	printerr("screenshot: " + message)
	get_tree().quit(1)
