COLORS = [
    ("slate", "slate", False), ("gray", "gray", False), ("zinc", "zinc", False),
    ("neutral", "neutral", False), ("stone", "stone", False),
    ("red", "rose", False), ("orange", "red", False), ("amber", "orange", True),
    ("yellow", "amber", True), ("lime", "emerald", True), ("green", "teal", False),
    ("emerald", "cyan", False), ("teal", "sky", False), ("cyan", "blue", False),
    ("sky", "indigo", False), ("blue", "violet", False), ("indigo", "purple", False),
    ("violet", "fuchsia", False), ("purple", "pink", False), ("fuchsia", "rose", False),
    ("pink", "rose", False), ("rose", "orange", False),
]

FIELDS = [
    "solid",
    "soft",
    "outline",
    "ghost",
    "link",
    "gradient",
    "glow",
    "glass",
    "text",
    "ink",
    "fill",
    "fill_soft",
    "line",
    "line_soft",
    "ring",
    "focus",
    "focus_within",
    "accent",
    "box_checked",
    "peer_solid",
    "on_solid",
    "on_soft",
    "on_text",
    "on_line",
    "checked_solid",
    "checked_soft",
    "checked_text",
    "checked_line",
    "progress",
    "stroke",
    "svg_fill",
    "gradient_text",
    "shadow",
    "hover_line",
]

BRIGHT = {"orange", "green", "emerald", "teal", "cyan", "sky"}
DARK_500 = {"slate", "gray", "zinc", "neutral", "stone", "indigo"}
INK_800 = {"orange", "amber", "yellow", "lime", "green"}
SOFT_800 = {"orange", "amber", "yellow", "lime", "green", "emerald", "teal", "cyan", "sky", "pink", "rose"}
MARKED_800 = {"orange", "amber", "yellow", "lime", "green"}

def tone(c, pair, light):
    base = 700 if c in BRIGHT else 600
    text = 700 if light or c in BRIGHT else 600
    soft = 800 if c in SOFT_800 else 700
    marked = 800 if c in MARKED_800 else 700
    focus = 700 if c == "yellow" else 600 if light or c in BRIGHT else 500
    box_dark = 600 if c in BRIGHT else 500
    solid = (f"bg-{c}-400 text-{c}-950 hover:bg-{c}-300 active:bg-{c}-500" if light
             else f"bg-{c}-{base} text-white hover:bg-{c}-{base + 100} active:bg-{c}-{base + 200}")
    on_solid = (f"data-[on=true]:bg-{c}-400 data-[on=true]:text-{c}-950" if light
                else f"data-[on=true]:bg-{c}-{base} data-[on=true]:text-white")
    checked_solid = (f"has-[:checked]:bg-{c}-400 has-[:checked]:text-{c}-950" if light
                     else f"has-[:checked]:bg-{c}-{base} has-[:checked]:text-white")
    if c in DARK_500:
        on_solid += f" dark:data-[on=true]:bg-{c}-500"
        checked_solid += f" dark:has-[:checked]:bg-{c}-500"
    gradient = (f"from-{c}-400 to-{pair}-500 text-{c}-950" if light
                else f"from-{c}-{base} to-{pair}-700 text-white")
    return {
        "solid": solid,
        "soft": f"bg-{c}-500/12 text-{c}-{soft} hover:bg-{c}-500/20 dark:bg-{c}-400/15 dark:text-{c}-300 dark:hover:bg-{c}-400/25",
        "outline": f"border border-{c}-500/60 text-{c}-700 hover:bg-{c}-500/10 dark:border-{c}-400/50 dark:text-{c}-300 dark:hover:bg-{c}-400/10",
        "ghost": f"text-{c}-700 hover:bg-{c}-500/10 dark:text-{c}-300 dark:hover:bg-{c}-400/10",
        "link": f"text-{c}-700 underline-offset-4 decoration-{c}-500/40 hover:underline dark:text-{c}-300",
        "gradient": f"bg-gradient-to-br {gradient} hover:brightness-110",
        "glow": f"shadow-lg shadow-{c}-500/40 hover:shadow-xl hover:shadow-{c}-500/50",
        "glass": f"border border-{c}-400/30 bg-{c}-500/15 text-{c}-800 backdrop-blur-md hover:bg-{c}-500/25 dark:border-{c}-300/20 dark:text-{c}-100",
        "text": f"text-{c}-{text} dark:text-{c}-400",
        "ink": f"text-{c}-{800 if c in INK_800 else 700} dark:text-{c}-300",
        "fill": f"bg-{c}-500",
        "fill_soft": f"bg-{c}-500/15 dark:bg-{c}-400/15",
        "line": f"border-{c}-500",
        "line_soft": f"border-{c}-500/30 dark:border-{c}-400/30",
        "ring": f"ring-{c}-500",
        "focus": f"focus-visible:outline-{c}-{focus}",
        "focus_within": f"focus-within:border-{c}-500 focus-within:ring-4 focus-within:ring-{c}-500/15 dark:focus-within:border-{c}-400",
        "accent": f"accent-{c}-600 dark:accent-{c}-500",
        "box_checked": f"checked:border-{c}-600 checked:bg-{c}-{base} dark:checked:border-{c}-500 dark:checked:bg-{c}-{box_dark}",
        "peer_solid": f"peer-checked:bg-{c}-{base} dark:peer-checked:bg-{c}-{box_dark}",
        "on_solid": on_solid,
        "on_soft": f"data-[on=true]:bg-{c}-500/15 data-[on=true]:text-{c}-{marked} dark:data-[on=true]:bg-{c}-400/15 dark:data-[on=true]:text-{c}-300",
        "on_text": f"data-[on=true]:text-{c}-{text} dark:data-[on=true]:text-{c}-400",
        "on_line": f"data-[on=true]:border-{c}-500",
        "checked_solid": checked_solid,
        "checked_soft": f"has-[:checked]:bg-{c}-500/15 has-[:checked]:text-{c}-{marked} dark:has-[:checked]:bg-{c}-400/15 dark:has-[:checked]:text-{c}-300",
        "checked_text": f"has-[:checked]:text-{c}-{text} dark:has-[:checked]:text-{c}-400",
        "checked_line": f"has-[:checked]:border-{c}-500 has-[:checked]:ring-1 has-[:checked]:ring-{c}-500",
        "progress": f"[&::-webkit-progress-value]:bg-{c}-500 [&::-moz-progress-bar]:bg-{c}-500",
        "stroke": f"stroke-{c}-500",
        "svg_fill": f"fill-{c}-500",
        "gradient_text": f"bg-gradient-to-r from-{c}-500 to-{pair}-500 bg-clip-text text-transparent dark:from-{c}-400 dark:to-{pair}-400",
        "shadow": f"shadow-{c}-500/30",
        "hover_line": f"hover:border-{c}-500/60",
    }

INK = {
    "solid": "bg-stone-900 text-white hover:bg-stone-700 active:bg-stone-950 dark:bg-white dark:text-stone-900 dark:hover:bg-stone-200",
    "soft": "bg-stone-900/[0.06] text-stone-800 hover:bg-stone-900/10 dark:bg-white/10 dark:text-stone-100 dark:hover:bg-white/15",
    "outline": "border border-stone-900/15 text-stone-800 hover:bg-stone-900/5 dark:border-white/20 dark:text-stone-100 dark:hover:bg-white/10",
    "ghost": "text-stone-700 hover:bg-stone-900/[0.06] dark:text-stone-200 dark:hover:bg-white/10",
    "link": "text-stone-900 underline-offset-4 decoration-stone-500/40 hover:underline dark:text-white",
    "gradient": "bg-gradient-to-br from-stone-700 to-stone-950 text-white hover:brightness-125 dark:from-stone-200 dark:to-stone-400 dark:text-stone-950",
    "glow": "shadow-lg shadow-stone-900/30 hover:shadow-xl hover:shadow-stone-900/40 dark:shadow-white/10",
    "glass": "border border-white/40 bg-white/40 text-stone-900 backdrop-blur-md hover:bg-white/60 dark:border-white/15 dark:bg-white/10 dark:text-white dark:hover:bg-white/15",
    "text": "text-stone-600 dark:text-stone-300",
    "ink": "text-stone-900 dark:text-white",
    "fill": "bg-stone-500",
    "fill_soft": "bg-stone-900/[0.06] dark:bg-white/10",
    "line": "border-stone-900 dark:border-white",
    "line_soft": "border-stone-900/10 dark:border-white/10",
    "ring": "ring-stone-900 dark:ring-white",
    "focus": "focus-visible:outline-stone-900 dark:focus-visible:outline-white",
    "focus_within": "focus-within:border-stone-900 focus-within:ring-4 focus-within:ring-stone-900/10 dark:focus-within:border-white dark:focus-within:ring-white/10",
    "accent": "accent-stone-900 dark:accent-white",
    "box_checked": "checked:border-stone-900 checked:bg-stone-900 dark:checked:border-white dark:checked:bg-white",
    "peer_solid": "peer-checked:bg-stone-900 dark:peer-checked:bg-white",
    "on_solid": "data-[on=true]:bg-stone-900 data-[on=true]:text-white dark:data-[on=true]:bg-white dark:data-[on=true]:text-stone-900",
    "on_soft": "data-[on=true]:bg-stone-900/[0.08] data-[on=true]:text-stone-950 dark:data-[on=true]:bg-white/10 dark:data-[on=true]:text-white",
    "on_text": "data-[on=true]:text-stone-950 dark:data-[on=true]:text-white",
    "on_line": "data-[on=true]:border-stone-900 dark:data-[on=true]:border-white",
    "checked_solid": "has-[:checked]:bg-stone-900 has-[:checked]:text-white dark:has-[:checked]:bg-white dark:has-[:checked]:text-stone-900",
    "checked_soft": "has-[:checked]:bg-white has-[:checked]:text-stone-950 has-[:checked]:shadow-sm dark:has-[:checked]:bg-white/15 dark:has-[:checked]:text-white",
    "checked_text": "has-[:checked]:text-stone-950 dark:has-[:checked]:text-white",
    "checked_line": "has-[:checked]:border-stone-900 has-[:checked]:ring-1 has-[:checked]:ring-stone-900 dark:has-[:checked]:border-white dark:has-[:checked]:ring-white",
    "progress": "[&::-webkit-progress-value]:bg-stone-900 [&::-moz-progress-bar]:bg-stone-900 dark:[&::-webkit-progress-value]:bg-white dark:[&::-moz-progress-bar]:bg-white",
    "stroke": "stroke-stone-900 dark:stroke-white",
    "svg_fill": "fill-stone-900 dark:fill-white",
    "gradient_text": "bg-gradient-to-r from-stone-950 to-stone-500 bg-clip-text text-transparent dark:from-white dark:to-stone-400",
    "shadow": "shadow-stone-900/20",
    "hover_line": "hover:border-stone-900/40 dark:hover:border-white/40",
}

def literal(name, values):
    body = "\n".join(f"    {key}: {values[key]!r},".replace("'", '"') for key in FIELDS)
    return f"pub(crate) const {name}: Tone = Tone {{\n{body}\n}};\n"

out = ["#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
       "pub struct Tone {"]
for key in FIELDS:
    out.append(f"    pub {key}: &'static str,")
out.append("}\n")
out.append(literal("INK", INK))
for c, pair, light in COLORS:
    out.append(literal(c.upper(), tone(c, pair, light)))
open("src/palette.rs", "w").write("\n".join(out))
print(f"wrote src/palette.rs: {len(COLORS) + 1} tones x {len(FIELDS)} fields")
