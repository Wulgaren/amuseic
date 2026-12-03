#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
};
layout(binding = 1) uniform sampler2D source;
void main() {
    float y = qt_TexCoord0.y;
    float mask = clamp(y / 0.12, 0.0, 1.0) * clamp((1.0 - y) / 0.12, 0.0, 1.0);
    vec4 c = texture(source, qt_TexCoord0);
    fragColor = vec4(c.rgb * mask * qt_Opacity, 0.0);
}
