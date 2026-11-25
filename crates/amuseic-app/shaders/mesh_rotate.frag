#version 440


layout(location = 0) in vec2 vUv;
layout(location = 1) in float vScrim;
layout(location = 0) out vec4 outColor;

layout(std140, binding = 0) uniform RotateBuf {
    mat4 uModels[3];
    float uBlackScrim;
    float uInstanceStep;
    float uMix;
    float uContrast;
    float uSaturation;
    float uFlipY;
    vec2 _pad0;
};

layout(binding = 1) uniform sampler2D uArtwork;
layout(binding = 2) uniform sampler2D uPrevious;

void main() {
    vec3 c = texture(uArtwork, vUv).rgb;
    if (uMix < 0.999) {
        c = mix(texture(uPrevious, vUv).rgb, c, uMix);
    }
    c = mix(c, vec3(0.0), vScrim);
    c = (c - 0.5) * uContrast + 0.5;
    float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = mix(vec3(l), c, uSaturation);
    outColor = vec4(c, 1.0);
}
