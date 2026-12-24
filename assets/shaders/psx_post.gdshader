shader_type canvas_item;
// Full-screen pass: ordered dithering, reduced colour depth and a soft vignette.

uniform sampler2D screen_texture : hint_screen_texture, repeat_disable, filter_nearest;
uniform float color_levels : hint_range(4.0, 64.0) = 28.0;
uniform float dither_strength : hint_range(0.0, 2.0) = 1.0;
uniform float brightness : hint_range(0.5, 3.0) = 1.0;
uniform float vignette : hint_range(0.0, 1.0) = 0.35;
uniform float danger : hint_range(0.0, 1.0) = 0.0; // Desaturates and reddens the edges.

const float BAYER[16] = float[](
	0.0, 8.0, 2.0, 10.0,
	12.0, 4.0, 14.0, 6.0,
	3.0, 11.0, 1.0, 9.0,
	15.0, 7.0, 13.0, 5.0);

void fragment() {
	vec3 color = texture(screen_texture, SCREEN_UV).rgb * brightness;
	float edge = smoothstep(0.35, 0.8, distance(SCREEN_UV, vec2(0.5)));
	color *= 1.0 - edge * vignette;
	float grey = dot(color, vec3(0.3, 0.59, 0.11));
	color = mix(color, vec3(grey * 1.15, grey * 0.8, grey * 0.8), danger * (0.35 + 0.65 * edge));
	ivec2 cell = ivec2(FRAGCOORD.xy) % 4;
	float threshold = (BAYER[cell.y * 4 + cell.x] + 0.5) / 16.0 - 0.5;
	color = floor(color * color_levels + 0.5 + threshold * dither_strength) / color_levels;
	COLOR = vec4(clamp(color, 0.0, 1.0), 1.0);
}
