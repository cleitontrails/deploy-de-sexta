shader_type spatial;
render_mode diffuse_lambert, specular_disabled;
// Opaque surfaces: almost everything in the game. The look is in psx.gdshaderinc.

#include "psx.gdshaderinc"

void vertex() {
	vec3 uvw;
	POSITION = psx_vertex(VERTEX, NORMAL, UV, MODELVIEW_MATRIX, PROJECTION_MATRIX, IN_SHADOW_PASS, uvw);
	affine_uv = uvw;
	paint = pow(COLOR.rgb, vec3(2.2));
}

void fragment() {
	vec3 texel = psx_texel() * paint;
	ALBEDO = texel * tint.rgb;
	EMISSION = texel * emission * emission_energy;
	ROUGHNESS = 1.0;
}
