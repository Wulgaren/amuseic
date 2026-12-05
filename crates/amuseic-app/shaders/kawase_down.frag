#version 440

layout(location = 0) in vec2 vUv;
layout(location = 0) out vec4 outColor;

layout(std140, binding = 0) uniform KawaseBuf {
    vec2 uHalfPixel;
    float uOffset;
    float uSaturation;
    float uFlipY;
    float uFlipUvY;
    float uRadius;
    float _pad0;
    vec2 uItemSize;
    vec2 _pad1;
    vec4 uUvRect;
};

layout(binding = 1) uniform sampler2D uTexture;

void main() {
    vec2 hp = uHalfPixel * uOffset;
    vec4 sum = texture(uTexture, vUv) * 4.0;
    sum += texture(uTexture, clamp(vUv - hp, vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + hp, vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2(hp.x, -hp.y), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv - vec2(hp.x, -hp.y), vec2(0.0), vec2(1.0)));
    outColor = sum * 0.125;
}
