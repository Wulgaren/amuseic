#version 440


layout(location = 0) in vec2 vUv;
layout(location = 0) out vec4 outColor;

layout(std140, binding = 0) uniform PinchBuf {
    float uPinchMix;
    float uWarpMix;
    float uWhiteScrim;
    float uBrightness;
    float uGrade;
    float uDitherStep;
    float uHueRotate;
    float uOpacity;
    float uFlipY;
    float uFlipUvY;
    vec2 _pad0;
};

layout(binding = 1) uniform sampler2D uBlurred;

float gradeWindow(float h, float centre, float halfWidth) {
    float d = abs(h - centre);
    d = mod(d, 360.0);
    d = min(d, 360.0 - d);
    return d < halfWidth ? 0.5 * (1.0 + cos(3.141592653589793 * d / halfWidth)) : 0.0;
}

vec3 grade(vec3 c) {
    float mx = max(c.r, max(c.g, c.b));
    float mn = min(c.r, min(c.g, c.b));
    float chroma = mx - mn;
    if (chroma < 1e-4 || mx < 1e-4) return c;
    float s = chroma / mx;
    float h;
    if (mx == c.r) h = mod((c.g - c.b) / chroma + 6.0, 6.0);
    else if (mx == c.g) h = (c.b - c.r) / chroma + 2.0;
    else h = (c.r - c.g) / chroma + 4.0;
    h *= 60.0;
    float wr = gradeWindow(h, 0.0, 56.0);
    float wb = gradeWindow(h, 241.0, 57.0);
    float value = mx * (1.0 - s * (0.336 * wr + 0.312 * wb));
    float sat = s * (1.0 - (1.0 - 0.828 * s) * (0.473 * wr + 0.397 * wb));
    vec3 t = (c - mn) / chroma;
    return value * (1.0 - sat * (1.0 - t));
}

vec3 rgb2hsl(vec3 c) {
    float maxC = max(c.r, max(c.g, c.b));
    float minC = min(c.r, min(c.g, c.b));
    float l = (maxC + minC) * 0.5;
    float d = maxC - minC;
    if (d < 0.0001) return vec3(0.0, 0.0, l);
    float s = d / (1.0 - abs(2.0 * l - 1.0));
    float h;
    if (maxC == c.r)      h = mod((c.g - c.b) / d, 6.0);
    else if (maxC == c.g) h = (c.b - c.r) / d + 2.0;
    else                  h = (c.r - c.g) / d + 4.0;
    h *= 0.16666667;
    return vec3(h, s, l);
}

vec3 hsl2rgb(vec3 hsl) {
    float h = hsl.x, s = hsl.y, l = hsl.z;
    if (s < 0.0001) return vec3(l);
    float q = l < 0.5 ? l * (1.0 + s) : l + s - l * s;
    float p = 2.0 * l - q;
    vec3 t = fract(vec3(h + 0.33333333, h, h - 0.33333333));
    vec3 rgb = clamp(abs(t * 6.0 - 3.0) - 1.0, 0.0, 1.0);
    return p + (q - p) * rgb;
}

float dither(vec2 position, float stepVal) {
    uvec2 p = uvec2(position);
    uint h = p.x * 0x8da6b343u ^ p.y * 0xd8163841u;
    h ^= h >> 16u;
    h *= 0x7feb352du;
    h ^= h >> 15u;
    h *= 0x846ca68bu;
    h ^= h >> 16u;
    float a = float(h & 0xffffu) / 65535.0;
    float b = float(h >> 16u) / 65535.0;
    return (a + b - 1.0) * stepVal;
}

void main() {
    vec4 s = texture(uBlurred, vUv);
    vec3 c = s.rgb / max(s.a, 1e-3);
    c = mix(c, vec3(1.0), uWhiteScrim);
    if (uGrade > 0.5) c = grade(c);
    c *= uBrightness;
    if (abs(uHueRotate) > 0.0001) {
        vec3 hsl = rgb2hsl(clamp(c, 0.0, 1.0));
        hsl.x = fract(hsl.x + uHueRotate * 0.15915494);
        c = hsl2rgb(hsl);
    }
    c += dither(gl_FragCoord.xy, uDitherStep);
    outColor = vec4(clamp(c, 0.0, 1.0), uOpacity);
}
