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
    float uOpacity;
    vec2 uItemSize;
    vec2 _pad1;
    vec4 uUvRect;
};

layout(binding = 1) uniform sampler2D uTexture;

void main() {
    vec2 hp = uHalfPixel * uOffset;
    vec4 sum = texture(uTexture, clamp(vUv + vec2(-hp.x * 2.0, 0.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2(-hp.x,  hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    sum += texture(uTexture, clamp(vUv + vec2(0.0,    hp.y * 2.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2( hp.x,  hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    sum += texture(uTexture, clamp(vUv + vec2( hp.x * 2.0, 0.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2( hp.x, -hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    sum += texture(uTexture, clamp(vUv + vec2(0.0,   -hp.y * 2.0), vec2(0.0), vec2(1.0)));
    sum += texture(uTexture, clamp(vUv + vec2(-hp.x, -hp.y), vec2(0.0), vec2(1.0))) * 2.0;
    vec4 col = sum / 12.0;

    if (abs(uSaturation - 1.0) > 0.001 && col.a > 1e-4) {
        vec3 rgb = col.rgb / col.a;
        float luma = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
        rgb = clamp(mix(vec3(luma), rgb, uSaturation), 0.0, 1.0);
        col.rgb = rgb * col.a;
    }

    float alpha = 1.0;
    if (uRadius > 0.0) {
        vec2 halfSize = max(uItemSize * 0.5, vec2(0.5));
        float r = clamp(uRadius, 0.0, min(halfSize.x, halfSize.y));
        vec2 localUv = (vUv - uUvRect.xy) / max(uUvRect.zw, vec2(1e-5));
        vec2 p = abs(localUv * uItemSize - halfSize) - (halfSize - vec2(r));
        float dist = length(max(p, vec2(0.0))) + min(max(p.x, p.y), 0.0) - r;
        alpha = 1.0 - smoothstep(-0.75, 0.75, dist);
    }

    float op = (uOpacity > 0.0) ? uOpacity : 1.0;
    float a = alpha * op;
    outColor = vec4(col.rgb * a, a);
}
