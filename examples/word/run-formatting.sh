#!/bin/bash
# run-formatting.sh — exercise the docx run (character) property surface.
#
# Each paragraph demonstrates one family of run-level formatting. Most lines set
# the run formatting on the paragraph's implicit run via `add ... --type paragraph`;
# the super/subscript line uses explicit `--type run` children for mixed runs.
#
# Families: weight/style, underline variants + color, strike/dstrike, case
# (caps/smallCaps), vertical align (super/subscript), color/size/highlight,
# per-script fonts (latin/eastAsia/cs), text effects (emboss/imprint/outline/
# shadow/vanish), character spacing/kerning/position, and language tagging.
# NOTE: intentionally NO `set -e`. Like the SDK twin's doc.batch, this script
# tolerates forward-compat 'UNSUPPORTED props' warnings (cmd_op exit 2) and
# keeps building so the full document is produced.
DOCX="$(dirname "$0")/run-formatting.docx"
echo "Building $DOCX ..."
rm -f "$DOCX"
cmd_op create "$DOCX"

heading() { cmd_op add "$DOCX" /body --type paragraph --prop "text=$1" --prop bold=true --prop size=14 --prop color=1F4E79 --prop spaceBefore=8pt; }

cmd_op add "$DOCX" /body --type paragraph --prop "text=Run / Character Formatting Showcase" --prop align=center --prop bold=true --prop size=20

# --- weight & style ---
heading "Weight & style"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Bold text" --prop bold=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=Italic text" --prop italic=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=Bold + italic" --prop bold=true --prop italic=true

# --- underline variants + color ---
heading "Underline"
cmd_op add "$DOCX" /body --type paragraph --prop "text=single" --prop underline=single
cmd_op add "$DOCX" /body --type paragraph --prop "text=double" --prop underline=double
cmd_op add "$DOCX" /body --type paragraph --prop "text=thick" --prop underline=thick
cmd_op add "$DOCX" /body --type paragraph --prop "text=dotted" --prop underline=dotted
cmd_op add "$DOCX" /body --type paragraph --prop "text=wave (red)" --prop underline=wave --prop underline.color=FF0000

# --- strikethrough ---
heading "Strikethrough"
cmd_op add "$DOCX" /body --type paragraph --prop "text=single strike" --prop strike=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=double strike" --prop dstrike=true

# --- case ---
heading "Case"
cmd_op add "$DOCX" /body --type paragraph --prop "text=all caps rendering" --prop caps=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=small caps rendering" --prop smallcaps=true

# --- vertical align: super / subscript (mixed runs) ---
heading "Super / subscript"
cmd_op add "$DOCX" /body --type paragraph --prop "text=E = mc"
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=2" --prop superscript=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=H"
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=2" --prop subscript=true
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=O"

# --- color / size / highlight ---
heading "Color, size, highlight"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Red 16pt" --prop color=C00000 --prop size=16
cmd_op add "$DOCX" /body --type paragraph --prop "text=Highlighted" --prop highlight=yellow

# --- per-script fonts ---
heading "Per-script fonts"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Latin Georgia + CJK 宋体" --prop font.latin=Georgia --prop font.eastAsia=SimSun --prop size=14

# --- text effects ---
heading "Text effects"
cmd_op add "$DOCX" /body --type paragraph --prop "text=emboss" --prop emboss=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=imprint" --prop imprint=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=outline" --prop outline=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=shadow" --prop shadow=true

# --- character spacing / position ---
heading "Character spacing & position"
cmd_op add "$DOCX" /body --type paragraph --prop "text=expanded spacing" --prop charSpacing=2pt
cmd_op add "$DOCX" /body --type paragraph --prop "text=raised 3pt" --prop position=3pt

# --- language ---
heading "Language tag"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Tagged en-US for spellcheck" --prop lang=en-US

# --- complex-script (cs) variants ---
heading "Complex-script variants"
cmd_op add "$DOCX" /body --type paragraph --prop "text=cs bold + italic + 14pt" --prop bold.cs=true --prop italic.cs=true --prop size.cs=14pt
cmd_op add "$DOCX" /body --type paragraph --prop "text=Right-to-left run" --prop rtl=true --prop direction=rtl

# --- theme fonts (resolve against the document theme) ---
heading "Theme fonts"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Latin/CS/EA theme fonts" --prop font.asciiTheme=minorHAnsi --prop font.hAnsiTheme=minorHAnsi --prop font.csTheme=minorBidi --prop font.eaTheme=minorEastAsia

# --- explicit per-script fonts + the `font` shorthand ---
heading "Per-script font keys"
cmd_op add "$DOCX" /body --type paragraph --prop "text=font shorthand (all scripts)" --prop font=Calibri
cmd_op add "$DOCX" /body --type paragraph --prop "text=cs + ea explicit fonts" --prop font.cs="Arial" --prop font.ea="SimSun"

# --- per-script language tags ---
heading "Per-script language"
cmd_op add "$DOCX" /body --type paragraph --prop "text=lang per script (latin/ea/cs)" --prop lang.latin=en-US --prop lang.ea=zh-CN --prop lang.cs=ar-SA

# --- run shading & hidden text ---
heading "Run shading & hidden text"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Yellow run shading" --prop shading=FFFF00
cmd_op add "$DOCX" /body --type paragraph --prop "text=Hidden (vanish) text" --prop vanish=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=No-proof (spellcheck off)" --prop noproof=true

# --- vertical alignment (vertAlign enum alias) ---
heading "vertAlign enum"
cmd_op add "$DOCX" /body --type paragraph --prop "text=vertAlign=superscript" --prop vertAlign=superscript

# --- WordprocessingML 2010 (w14) text effects ---
heading "w14 text effects"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Text fill color" --prop textFill=FF0000 --prop size=16
cmd_op add "$DOCX" /body --type paragraph --prop "text=Text outline" --prop textOutline=1pt-FF0000 --prop size=16
cmd_op add "$DOCX" /body --type paragraph --prop "text=w14 glow" --prop w14glow=FF0000 --prop size=16
cmd_op add "$DOCX" /body --type paragraph --prop "text=w14 reflection" --prop w14reflection=true --prop size=16
cmd_op add "$DOCX" /body --type paragraph --prop "text=w14 shadow" --prop w14shadow=FF0000 --prop size=16

# --- character border, kerning, EastAsian layout, run style ---
# kern / eastAsianLayout route to the paragraph's implicit run; bdr and a
# run-level rStyle must be set on explicit `--type run` children (on a
# paragraph, `bdr`/`rStyle` bind the paragraph border / paragraph-mark style).
heading "Border, kerning, EastAsian layout, run style"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Kerning on (28 = 14pt threshold)" --prop kern=28
cmd_op add "$DOCX" /body --type paragraph --prop "text=EastAsian layout 縦中横 (vert + combine)" --prop eastAsianLayout.vert=true --prop eastAsianLayout.combine=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=Boxed run: "
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=single border" --prop bdr=single
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=  red 0.5pt" --prop "bdr=single;4;FF0000;0"
cmd_op add "$DOCX" /body --type paragraph --prop "text=Run character style: "
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=Emphasis" --prop rStyle=Emphasis

# --- emphasis mark + legacy / visibility effects ---
# These run keys are handled by the generic typed-attribute fallback (no
# curated case in the handler) but still round-trip through add/set/get.
# em = 着重号 (East-Asian emphasis dots): dot=above, underDot=below, circle.
heading "Emphasis mark & visibility effects"
cmd_op add "$DOCX" /body --type paragraph --prop "text=着重号 dots above (em=dot)" --prop em=dot
cmd_op add "$DOCX" /body --type paragraph --prop "text=着重号 dots below (em=underDot)" --prop em=underDot
cmd_op add "$DOCX" /body --type paragraph --prop "text=Circle emphasis (em=circle)" --prop em=circle
cmd_op add "$DOCX" /body --type paragraph --prop "text=Legacy text animation (effect=blinkBackground)" --prop effect=blinkBackground
cmd_op add "$DOCX" /body --type paragraph --prop "text=Hidden in web layout (webHidden)" --prop webHidden=true
cmd_op add "$DOCX" /body --type paragraph --prop "text=Fit run to 1 inch (fitText=1440 twips)" --prop fitText=1440
# snapToGrid is also a paragraph property, so set it on an explicit run child to
# demonstrate the run-level flag unambiguously; specVanish is run-only.
cmd_op add "$DOCX" /body --type paragraph --prop "text=Layout grid + special vanish: "
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=snapToGrid=false" --prop snapToGrid=false
cmd_op add "$DOCX" "/body/p[last()]" --type run --prop "text=  specVanish" --prop specVanish=true

cmd_op validate "$DOCX"
echo "Created: $DOCX"
