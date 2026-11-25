#version 440


layout(location = 0) in vec2 aUv;
layout(location = 1) in vec2 aFrom;
layout(location = 2) in vec2 aTo;

layout(location = 0) out vec2 vUv;

layout(std140, binding = 0) uniform PinchBuf {
    float uPinchMix;
    float uWarpMix;
    float uWhiteScrim;
    float uBrightness;
    float uGrade;
    float uDitherStep;
    float uHueRotate;
    float uOpacity;
    float uFlipY;
    float uFlipUvY;
    vec2 _pad0;
};

void main() {
    vec2 base = (aUv - 0.5) * (2.0 + 0.5 * (1.0 - uPinchMix));
    vec2 warped = mix(aFrom, aTo, uWarpMix);
    vec2 position = mix(base, warped, uPinchMix);
    vUv = uFlipUvY > 0.5 ? vec2(aUv.x, 1.0 - aUv.y) : aUv;
    gl_Position = vec4(position.x, position.y * uFlipY, 0.0, 1.0);
}
