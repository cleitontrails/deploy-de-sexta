shader_type spatial;
render_mode diffuse_lambert, specular_disabled, blend_mix, depth_draw_never, shadows_disabled;
// Glass walls. The brightness of the texture is the opacity: streaks and a frosted band.

#include "psx.gdshaderinc"

uniform float opacity : hint_range(0.0, 1.0) = 0.5;

void vertex() {
	vec3 uvw;
	POSITION = psx_vertex(VERTEX, NORMAL, UV, MODELVIEW_MATRIX, PROJECTION_MATRIX, IN_SHADOW_PASS, uvw);
	affine_uv = uvw;
	paint = pow(COLOR.rgb, vec3(2.2));
}

void fragment() {
	ALBEDO = tint.rgb;
	EMISSION = tint.rgb * emission_energy;
	ALPHA = psx_texel().r * opacity;
	ROUGHNESS = 1.0;
}
