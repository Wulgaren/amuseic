#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec4 uColor;
    vec2 uSize;
    vec2 uBoxSize;
    vec2 uOffset;
    float uRadius;
    float uBlur;
    float uSpread;
    float uHollow;
};

float roundedBoxSdf(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

void main() {
    vec2 pos = qt_TexCoord0 * uSize - uSize * 0.5;
    vec2 halfBox = max(uBoxSize * 0.5, vec2(0.5));
    float r = clamp(uRadius, 0.0, min(halfBox.x, halfBox.y));

    vec2 shadowHalf = max(halfBox + vec2(uSpread), vec2(0.5));
    float shadowR = clamp(r + uSpread, 0.0, min(shadowHalf.x, shadowHalf.y));
    float d = roundedBoxSdf(pos - uOffset, shadowHalf, shadowR);

    float sigma = max(uBlur * 0.5, 0.5);
    float x = d / (sigma * 1.41421356);
    float ax = abs(x);
    float t = 1.0 / (1.0 + 0.3275911 * ax);
    float erfApprox = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * exp(-ax * ax);
    float erfSigned = (x < 0.0) ? -erfApprox : erfApprox;
    float shadowAlpha = 0.5 * (1.0 - erfSigned);

    if (uHollow > 0.5) {
        float innerD = roundedBoxSdf(pos, halfBox, r);
        shadowAlpha *= smoothstep(-0.75, 0.75, innerD);
    }

    float a = uColor.a * shadowAlpha * qt_Opacity;
    fragColor = vec4(uColor.rgb * a, a);
}
