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
};

layout(binding = 1) uniform sampler2D uTexture;

void main() {
    vec2 hp = uHalfPixel * uOffset;
    vec4 sum = texture(uTexture, vUv) * 4.0;
    sum += texture(uTexture, vUv - hp);
    sum += texture(uTexture, vUv + hp);
    sum += texture(uTexture, vUv + vec2(hp.x, -hp.y));
    sum += texture(uTexture, vUv - vec2(hp.x, -hp.y));
    outColor = sum * 0.125;
}
