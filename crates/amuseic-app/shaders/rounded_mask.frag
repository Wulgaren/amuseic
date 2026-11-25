#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 uSize;
    float uRadius;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    vec4 col = texture(source, qt_TexCoord0);
    vec2 halfSize = max(uSize * 0.5, vec2(0.5));
    float r = clamp(uRadius, 0.0, min(halfSize.x, halfSize.y));
    vec2 p = abs(qt_TexCoord0 * uSize - halfSize) - (halfSize - vec2(r));
    float dist = length(max(p, vec2(0.0))) + min(max(p.x, p.y), 0.0) - r;
    float alpha = 1.0 - smoothstep(-0.75, 0.75, dist);
    fragColor = col * (alpha * qt_Opacity);
}
