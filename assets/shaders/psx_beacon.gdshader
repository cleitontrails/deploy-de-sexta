shader_type spatial;
render_mode unshaded, fog_disabled, shadows_disabled;
// Screens and signs that guide the player from across the floor: they fade with distance,
// but the fog never swallows them.

#include "psx.gdshaderinc"

uniform float fade_distance = 60.0;

varying float view_distance;

void vertex() {
	view_distance = length((MODELVIEW_MATRIX * vec4(VERTEX, 1.0)).xyz);
	vec3 uvw;
	POSITION = psx_vertex(VERTEX, NORMAL, UV, MODELVIEW_MATRIX, PROJECTION_MATRIX, IN_SHADOW_PASS, uvw);
	affine_uv = uvw;
	paint = pow(COLOR.rgb, vec3(2.2));
}

void fragment() {
	float fade = clamp(1.0 - view_distance / fade_distance, 0.12, 1.0);
	ALBEDO = psx_texel() * paint * tint.rgb * emission_energy * fade * fade;
}
