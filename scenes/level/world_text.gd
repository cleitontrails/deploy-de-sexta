class_name WorldText
extends Label3D
## Text on screens, posters and signs. The template uses the placeholders of GameNames.

@export_multiline var template: String = ""
## Above zero, shows only this many lines and rolls through the rest like a log.
@export var rolling_lines: int = 0
@export var line_seconds: float = 1.6

var _lines: PackedStringArray = PackedStringArray()
var _first: int = 0
var _left: float = 0.0


func _ready() -> void:
	text = GameNames.current().fill(template)
	_lines = text.split("\n")
	_left = line_seconds
	set_process(rolling_lines > 0)
	if rolling_lines > 0:
		_show_window()


func _process(delta: float) -> void:
	_left -= delta
	if _left <= 0.0:
		_left = line_seconds
		_first = (_first + 1) % _lines.size()
		_show_window()


func _show_window() -> void:
	var shown: PackedStringArray = PackedStringArray()
	for i: int in mini(rolling_lines, _lines.size()):
		shown.append(_lines[(_first + i) % _lines.size()])
	text = "\n".join(shown)
