cbuffer CardUniforms : register(b0) {
    float4 rect;   // x, y, w, h (pixels, width measured at mid-height)
    float4 screen; // screen_w, screen_h, corner_radius, shadow_pad
    float4 style;  // focus (0..1), alpha, hover, mode
    float4 image;  // drawn image w, h, horizontal offset (pixels), slope
};

static const float MODE_PREVIEW = 1.0;
static const float MODE_SHADE = 2.0;

Texture2D card_tex : register(t0);
SamplerState card_samp : register(s0);

struct VSOut {
    float4 pos : SV_Position;
    float2 local_px : TEXCOORD0;
};

VSOut VSMain(uint id : SV_VertexID) {
    float2 corner = float2(id & 1, (id >> 1) & 1);
    float2 pad = float2(screen.w + abs(image.w) * rect.w * 0.5, screen.w);
    float2 px = rect.xy - pad + corner * (rect.zw + pad * 2.0);
    float2 ndc = (px / screen.xy) * 2.0 - 1.0;
    ndc.y = -ndc.y;

    VSOut o;
    o.pos = float4(ndc, 0.0, 1.0);
    o.local_px = px - rect.xy;
    return o;
}

float sd_parallelogram(float2 p, float wi, float he, float sk) {
    float2 e = float2(sk, he);
    p = p.y < 0.0 ? -p : p;
    float2 w = p - e;
    w.x -= clamp(w.x, -wi, wi);
    float2 d = float2(dot(w, w), -w.y);
    float s = p.x * e.y - p.y * e.x;
    p = s < 0.0 ? -p : p;
    float2 v = p - float2(wi, 0.0);
    v -= e * clamp(dot(v, e) / dot(e, e), -1.0, 1.0);
    d = min(d, float2(dot(v, v), wi * he - abs(s)));
    return sqrt(d.x) * sign(-d.y);
}

float sd_card(float2 p, float2 half_size, float r, float slope) {
    float he = half_size.y - r;
    float wi = half_size.x - r * sqrt(1.0 + slope * slope);
    return sd_parallelogram(p, wi, he, -slope * he) - r;
}

float4 PSMain(VSOut i) : SV_Target {
    float2 half_size = rect.zw * 0.5;
    float2 p = i.local_px - half_size;
    float focus = style.x;
    float alpha = style.y;
    float mode = style.w;

    if (mode == MODE_SHADE) {
        float y = i.local_px.y / rect.w;
        float a = (0.10 + 0.68 * smoothstep(0.38, 1.0, y)) * alpha;
        return float4(0.0, 0.0, 0.0, a);
    }

    float2 uv = saturate(0.5 + (p + float2(image.z, 0.0)) / image.xy);
    float3 col = card_tex.Sample(card_samp, uv).rgb;

    if (mode == MODE_PREVIEW) {
        return float4(col * alpha, alpha);
    }

    float d = sd_card(p, half_size, screen.z, image.w);
    float card_mask = saturate(0.5 - d);

    float ds = sd_card(p - float2(0.0, 12.0), half_size, screen.z, image.w);
    float shadow_a = exp(-max(ds, 0.0) * 0.07) * lerp(0.22, 0.55, focus);
    shadow_a *= saturate((screen.w - max(ds, 0.0)) / 12.0);

    col *= lerp(0.58, 1.0, max(focus, style.z * 0.7));

    float rim_w = lerp(1.2, 3.0, focus);
    float rim = smoothstep(-rim_w - 0.6, -rim_w + 0.6, d) * card_mask;
    col = lerp(col, float3(1.0, 1.0, 1.0), rim * lerp(0.16, 0.95, max(focus, style.z * 0.5)));

    float out_a = card_mask + shadow_a * (1.0 - card_mask);
    return float4(col * card_mask, out_a) * alpha;
}
