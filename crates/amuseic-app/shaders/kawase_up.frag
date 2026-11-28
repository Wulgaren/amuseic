#version 440

layout(location = 0) in vec2 vUv;
layout(location = 0) out vec4 outColor;

layout(std140, binding = 0) uniform KawaseBuf {
    vec2 uHalfPixel;
    float uOffset;
    float uSaturation;
    float uFlipY;
    float uFlipUvY;
    vec2 _pad;
};

layout(binding = 1) uniform sampler2D uTexture;

void main() {
    vec2 hp = uHalfPixel * uOffset;
    vec4 sum = texture(uTexture, clamp(vUv + vec2(-hp.x * 2.0, 0.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2(-hp.x, hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    sum += texture(uTexture, clamp(vUv + vec2(0.0, hp.y * 2.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2(hp.x, hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    sum += texture(uTexture, clamp(vUv + vec2(hp.x * 2.0, 0.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2(hp.x, -hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    sum += texture(uTexture, clamp(vUv + vec2(0.0, -hp.y * 2.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2(-hp.x, -hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    vec4 col = sum / 12.0;

    if (abs(uSaturation - 1.0) > 0.001 && col.a > 1e-4) {
        vec3 rgb = col.rgb / col.a;
        float luma = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
        rgb = clamp(mix(vec3(luma), rgb, uSaturation), 0.0, 1.0);
        col.rgb = rgb * col.a;
    }

    outColor = vec4(col.rgb, 1.0);
}
