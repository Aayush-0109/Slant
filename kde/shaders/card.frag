#version 440
// SPDX-License-Identifier: MIT
// One card: a rounded parallelogram cut out of a wallpaper, with a border and a soft shadow.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float slope;
    float radius;
    float emphasis;
    vec2 itemSize;
    vec2 cardSize;
    vec2 pictureSize;
    float loaded;
};
layout(binding = 1) uniform sampler2D source;

const vec3 PLACEHOLDER = vec3(0.11, 0.13, 0.16);
const float SHADOW_REACH = 26.0;

float parallelogramDistance(vec2 p, float halfWidth, float halfHeight, float skew)
{
    vec2 e = vec2(skew, halfHeight);
    p = p.y < 0.0 ? -p : p;
    vec2 w = p - e;
    w.x -= clamp(w.x, -halfWidth, halfWidth);
    vec2 d = vec2(dot(w, w), -w.y);
    float s = p.x * e.y - p.y * e.x;
    p = s < 0.0 ? -p : p;
    vec2 v = p - vec2(halfWidth, 0.0);
    v -= e * clamp(dot(v, e) / dot(e, e), -1.0, 1.0);
    d = min(d, vec2(dot(v, v), halfWidth * halfHeight - abs(s)));
    return sqrt(d.x) * sign(-d.y);
}

float cardDistance(vec2 p)
{
    float halfHeight = cardSize.y * 0.5 - radius;
    float halfWidth = cardSize.x * 0.5 - radius * sqrt(1.0 + slope * slope);
    return parallelogramDistance(p, halfWidth, halfHeight, -slope * halfHeight) - radius;
}

void main()
{
    vec2 p = (qt_TexCoord0 - 0.5) * itemSize;
    float d = cardDistance(p);

    float body = 1.0 - smoothstep(-0.7, 0.7, d);
    float line = mix(1.0, 2.6, emphasis);
    float border = body * smoothstep(-line - 0.7, -line + 0.7, d);

    vec3 picture = texture(source, p / pictureSize + 0.5).rgb;
    vec3 color = mix(PLACEHOLDER, picture, loaded) * mix(0.62, 1.0, emphasis);
    color = mix(color, vec3(1.0), border * mix(0.16, 0.95, emphasis));

    float away = clamp(cardDistance(p - vec2(0.0, 6.0)) / SHADOW_REACH, 0.0, 1.0);
    float shadow = (1.0 - away) * (1.0 - away) * mix(0.22, 0.5, emphasis);
    float alpha = body + shadow * (1.0 - body);
    fragColor = vec4(color * body, alpha) * qt_Opacity;
}
