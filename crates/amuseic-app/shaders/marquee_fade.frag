#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float uFadeStop;
    float uLeftStrength;
    float uRightStrength;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    vec4 col = texture(source, qt_TexCoord0);
    float w = max(uFadeStop, 0.0001);
    float leftFade = mix(1.0, smoothstep(0.0, w, qt_TexCoord0.x), clamp(uLeftStrength, 0.0, 1.0));
    float rightFade = mix(1.0, smoothstep(0.0, w, 1.0 - qt_TexCoord0.x), clamp(uRightStrength, 0.0, 1.0));
    fragColor = col * (leftFade * rightFade * qt_Opacity);
}
