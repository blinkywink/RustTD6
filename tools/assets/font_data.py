"""What font.json holds of a TMP font asset's letters (export_font.py, export_languages.py)."""


def glyphs(t):
    """Codepoint -> [x, y from the top, w, h in the atlas, bearing x, bearing y, advance, width, height]. The letter's own size is not its atlas
    rectangle's (whole pixels): TMP_Text.GenerateTextMesh stretches the one over the other, up to 0.75 of a unit a letter."""
    by_index = {g["m_Index"]: g for g in t["m_GlyphTable"]}
    out = {}
    for c in t["m_CharacterTable"]:
        g = by_index.get(c["m_GlyphIndex"])
        if g is not None:
            r, m = g["m_GlyphRect"], g["m_Metrics"]
            out[c["m_Unicode"]] = [r["m_X"], t["m_AtlasHeight"] - r["m_Y"] - r["m_Height"], r["m_Width"], r["m_Height"],
                                   m["m_HorizontalBearingX"], m["m_HorizontalBearingY"], m["m_HorizontalAdvance"], m["m_Width"], m["m_Height"]]
    return out


def kerning(t):
    """TMP_FontFeatureTable's pairs, the letters that stand closer or further apart: "first,second" codepoints -> [place and advance of the first,
    place and advance of the second], font units."""
    by_glyph = {}
    for c in t["m_CharacterTable"]:
        by_glyph.setdefault(c["m_GlyphIndex"], []).append(c["m_Unicode"])
    out = {}
    for r in (t.get("m_FontFeatureTable") or {}).get("m_GlyphPairAdjustmentRecords") or []:
        a, b = r["m_FirstAdjustmentRecord"], r["m_SecondAdjustmentRecord"]
        v = [round(x["m_GlyphValueRecord"][k], 4) for x in (a, b) for k in ("m_XPlacement", "m_XAdvance")]
        if any(v):
            for p in by_glyph.get(a["m_GlyphIndex"], []):
                for q in by_glyph.get(b["m_GlyphIndex"], []):
                    out[f"{p},{q}"] = v
    return out
