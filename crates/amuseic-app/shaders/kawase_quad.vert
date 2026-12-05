#version 440

layout(location = 0) out vec2 vUv;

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

void main() {
    vec2 p[3] = vec2[3](vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    vec2 position = p[gl_VertexIndex];
    vUv = position * 0.5 + 0.5;
    if (uFlipUvY > 0.5) {
        vUv.y = 1.0 - vUv.y;
    }
    vUv = uUvRect.xy + vUv * uUvRect.zw;
    gl_Position = vec4(position.x, position.y * uFlipY, 0.0, 1.0);
}
