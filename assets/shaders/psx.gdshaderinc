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
varying vec3 paint; // Linear vertex colour, so that one material serves many coloured boxes.

// Returns the clip position and writes the affine texture coordinates.
vec4 psx_vertex(vec3 vertex, vec3 normal, vec2 mesh_uv, mat4 modelview, mat4 projection,
		bool shadow_pass, out vec3 uvw) {
	vec2 uv = mesh_uv;
	if (box_projection) {
		vec3 n = abs(normal);
		if (n.y > 0.5) {
			uv = vertex.xz;
		} else if (n.x > 0.5) {
			uv = vec2(vertex.z, -vertex.y);
		} else {
			uv = vec2(vertex.x, -vertex.y);
		}
	}
	uv = uv * uv_scale + uv_offset;

	vec4 clip = projection * (modelview * vec4(vertex, 1.0));
	float w = 1.0;
	// Vertices behind the camera cannot be snapped or mapped affinely.
	if (clip.w > 0.05 && !shadow_pass) {
		vec2 ndc = clip.xy / clip.w;
		vec2 snapped = floor(ndc * psx_snap_resolution + 0.5) / psx_snap_resolution;
		clip.xy = mix(ndc, snapped, psx_snap_strength) * clip.w;
		w = mix(1.0, clip.w, psx_affine_amount);
	}
	uvw = vec3(uv * w, w);
	return clip;
}

vec3 psx_texel() {
	return texture(albedo_texture, affine_uv.xy / affine_uv.z).rgb;
}
