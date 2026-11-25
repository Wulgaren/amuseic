#version 440


layout(location = 0) out vec2 vUv;
layout(location = 1) out float vScrim;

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

void main() {
    vec2 quad[4] = vec2[4](vec2(-1.0, -1.0), vec2(-1.0, 1.0), vec2(1.0, 1.0), vec2(1.0, -1.0));
    vec2 uvs[4]  = vec2[4](vec2(0.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0));
    int order[6] = int[6](0, 1, 2, 0, 2, 3);
    int k = order[gl_VertexIndex];
    vec4 pos = uModels[gl_InstanceIndex] * vec4(quad[k], 0.0, 1.0);
    pos.y *= uFlipY;
    gl_Position = pos;
    vUv = uvs[k];
    vScrim = uBlackScrim + float(gl_InstanceIndex) * uInstanceStep;
}
