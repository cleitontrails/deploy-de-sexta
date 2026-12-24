shader_type spatial;
render_mode diffuse_lambert, specular_disabled;
// PS1-style surface: vertex snapping, partial affine mapping and nearest filtering.
// The three globals are edited in Project Settings > Shader Globals.

global uniform vec2 psx_snap_resolution; // Grid cells in half a screen; lower = more jitter.
global uniform float psx_snap_strength : hint_range(0.0, 1.0);
global uniform float psx_affine_amount : hint_range(0.0, 1.0);

uniform sampler2D albedo_texture : source_color, filter_nearest, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
uniform vec3 emission : source_color = vec3(0.0);
uniform float emission_energy = 0.0;
// Box projection in object space (metres), so that box size never stretches the texture.
uniform bool box_projection = true;
uniform vec2 uv_scale = vec2(0.5, 0.5);
uniform vec2 uv_offset = vec2(0.0, 0.0);

varying vec3 affine_uv;

void vertex() {
	vec2 uv = UV;
	if (box_projection) {
		vec3 n = abs(NORMAL);
		if (n.y > 0.5) {
			uv = VERTEX.xz;
		} else if (n.x > 0.5) {
			uv = vec2(VERTEX.z, -VERTEX.y);
		} else {
			uv = vec2(VERTEX.x, -VERTEX.y);
		}
	}
	uv = uv * uv_scale + uv_offset;

	vec4 clip = PROJECTION_MATRIX * (MODELVIEW_MATRIX * vec4(VERTEX, 1.0));
	float w = 1.0;
	// Vertices behind the camera cannot be snapped or mapped affinely.
	if (clip.w > 0.05 && !IN_SHADOW_PASS) {
		vec2 ndc = clip.xy / clip.w;
		vec2 snapped = floor(ndc * psx_snap_resolution + 0.5) / psx_snap_resolution;
		clip.xy = mix(ndc, snapped, psx_snap_strength) * clip.w;
		w = mix(1.0, clip.w, psx_affine_amount);
	}
	POSITION = clip;
	affine_uv = vec3(uv * w, w);
}

void fragment() {
	vec4 texel = texture(albedo_texture, affine_uv.xy / affine_uv.z);
	ALBEDO = texel.rgb * tint.rgb;
	EMISSION = texel.rgb * emission * emission_energy;
	ROUGHNESS = 1.0;
}
