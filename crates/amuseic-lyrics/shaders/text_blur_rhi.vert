#version 440

layout(location = 0) out vec2 vUv;

layout(std140, binding = 0) uniform BlurBuf {
    vec2 uTexel;
    vec2 uDir;
    float uSigma;
    int uRadius;
    float uFlipY;
    float uFlipUvY;
    float uOpacity;
    float _pad0;
    float _pad1;
    float _pad2;
};

void main() {
    vec2 p[3] = vec2[3](vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    vec2 position = p[gl_VertexIndex];
    vUv = position * 0.5 + 0.5;
    if (uFlipUvY > 0.5) {
        vUv.y = 1.0 - vUv.y;
    }
    gl_Position = vec4(position.x, position.y * uFlipY, 0.0, 1.0);
}
