// Zero tile scale selects the custom coordinates here instead of repeated UVs.
vec3 labelColour(int material, vec2 st, vec3 at, vec3 registration) {
    if (material != 31) {
        if (!gl_FrontFacing || abs(at.z - .03) > .001)
            return vec3(147., 154., 156.) / 255.;
        if (material == 33)
            return texture(atlas, vec2(at.x / .84 + .5, (at.y - 1.9) / .6)).rgb;
        vec2 board = material == 34 ? vec2((at.x - 6.5) * 3.1 / 3.4, (at.y - 5.15) / 1.3)
                                    : vec2(at.x, at.y - 2.4);
        ivec3 bits = ivec3(round((1. - registration) * 1024.));
        float count = clamp(float(bits.z), 1., 6.);
        float lane = clamp((board.x + 1.5) * count / 3., 0., count - .00001);
        int slot = int(lane);
        int glyph = (bits[slot / 3] >> (3 * (slot % 3))) & 7;
        vec2 grid = vec2(4., 2.);
        vec2 coord = (vec2(glyph % 4, glyph / 4) + vec2(fract(lane), board.y)) / grid;
        vec2 cell = vec2(lane, board.y) / grid;
        vec3 ink = textureGrad(atlas, coord, dFdx(cell), dFdy(cell)).rgb;
        float inside = min(1.55 - abs(board.x), min(board.y, 1. - board.y));
        float edge = abs(inside - .05) - .015;
        if (min(lane, count-lane) > .5 && abs(board.y - .5) < .35)
            edge = min(edge, abs(lane - round(lane)) * 3. / count - .012);
        float aa = max(.0005, .5 * fwidth(edge));
        return mix(vec3(229., 232., 226.) / 255., ink, smoothstep(-aa, aa, edge));
    }
    ivec3 codes = ivec3(round(registration));
    bool green = codes.z >= 4096;
    float count = green ? 8. : 7.;
    vec2 cell = vec2((st.x - .03) * count / .94, st.y);
    float x = clamp(cell.x, 0., count - .00001);
    int slot = int(x);
    int glyph = (codes[slot / 3] >> (6 * (slot % 3))) & 63;
    vec2 tileIndex = vec2(glyph % 8, glyph / 8 + (green ? 5 : 0));
    vec2 grid = vec2(8., 10.);
    // Differentiate the continuous cell coordinate, so changing glyphs
    // doesn't look like a huge texture footprint to the mip selector.
    vec2 coord = (tileIndex + vec2(fract(x), st.y)) / grid;
    vec3 ink = textureGrad(atlas, coord, dFdx(cell)/grid, dFdy(cell)/grid).rgb;
    vec2 margin = min(st, 1. - st) * vec2(1., .3);
    float edge = min(margin.x, margin.y);
    float aa = max(.0005, .5 * fwidth(edge));
    float rim = smoothstep(.006-aa, .006+aa, edge) - smoothstep(.014-aa, .014+aa, edge);
    vec3 line = green ? vec3(18.,29.,34.) : vec3(225.,225.,215.);
    return mix(ink, line / 255., rim);
}
