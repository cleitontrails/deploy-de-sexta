class_name PixelSign
extends MultiMeshInstance3D
## The company's name on the wall, one cube per pixel of the game's own font.
## The first letter has its stem in one colour and its arms in the other.

const FONT_SIZE: int = 12
const LETTER_GAP: int = 1

@export var font: FontFile
@export var pixel: float = 0.13
@export var main_color: Color = Color(0.07, 0.12, 0.36)
@export var accent_color: Color = Color(0.8, 0.09, 0.1)

var text: String = ""
var cells: Array[Vector2i] = []


func _ready() -> void:
	text = GameNames.current().company.to_upper()
	var accents: Array[bool] = []
	var cursor: int = 0
	for i: int in text.length():
		var width: int = 0
		for cell: Vector2i in _glyph(text[i]):
			cells.append(cell + Vector2i(cursor, 0))
			accents.append(i == 0 and cell.x > 0)
			width = maxi(width, cell.x + 1)
		cursor += width + LETTER_GAP
	var cube: BoxMesh = BoxMesh.new()
	cube.size = Vector3(pixel, pixel, pixel * 0.6)
	cube.material = material_override
	multimesh = MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.use_colors = true
	multimesh.mesh = cube
	multimesh.instance_count = cells.size()
	# In the font, capital letters take rows 3 to 9.
	var middle: Vector2 = Vector2(0.5 * (cursor - LETTER_GAP - 1), 6.0)
	for i: int in cells.size():
		var at: Vector3 = Vector3(cells[i].x - middle.x, middle.y - cells[i].y, 0.0)
		multimesh.set_instance_transform(i, Transform3D(Basis.IDENTITY, at * pixel))
		multimesh.set_instance_color(i, accent_color if accents[i] else main_color)


## Lit pixels of a character, from its top left corner in the font's texture.
func _glyph(character: String) -> Array[Vector2i]:
	var server: TextServer = TextServerManager.get_primary_interface()
	var rid: RID = font.get_rids()[0]
	var size: Vector2i = Vector2i(FONT_SIZE, 0)
	var glyph: int = server.font_get_glyph_index(rid, FONT_SIZE, character.unicode_at(0), 0)
	var area: Rect2 = server.font_get_glyph_uv_rect(rid, size, glyph)
	var page: int = server.font_get_glyph_texture_idx(rid, size, glyph)
	var lit: Array[Vector2i] = []
	if page < 0:
		return lit
	var image: Image = server.font_get_texture_image(rid, size, page)
	for x: int in int(area.size.x):
		for y: int in int(area.size.y):
			if image.get_pixel(int(area.position.x) + x, int(area.position.y) + y).a > 0.5:
				lit.append(Vector2i(x, y))
	return lit
