pub const SHEET: &str = "[--ps-ink:#1c1917] [--ps-text:#44403c] [--ps-dim:#6b645f] [--ps-line:rgb(28_25_23/0.13)] [--ps-wash:rgb(28_25_23/0.05)] [--ps-paper:#fff] [--ps-k:78%] dark:[--ps-ink:#fafaf9] dark:[--ps-text:#d6d3d1] dark:[--ps-dim:#a8a29e] dark:[--ps-line:rgb(255_255_255/0.15)] dark:[--ps-wash:rgb(255_255_255/0.07)] dark:[--ps-paper:#0c0a09] dark:[--ps-k:62%]";
pub const NIGHT: &str = "[--ps-ink:#fafaf9] [--ps-text:#d6d3d1] [--ps-dim:#a8a29e] [--ps-line:rgb(255_255_255/0.15)] [--ps-wash:rgb(255_255_255/0.07)] [--ps-paper:#0c0a09] [--ps-k:62%]";
pub const SEPIA: &str = "[--ps-ink:#33261a] [--ps-text:#4c3d2e] [--ps-dim:#75634f] [--ps-line:rgb(80_55_30/0.2)] [--ps-wash:rgb(80_55_30/0.08)] [--ps-paper:#f8f0e0] [--ps-k:80%]";

pub struct Theme {
    pub name: &'static str,
    pub vars: &'static str,
    pub tint: &'static str,
    pub night: bool,
    pub paper: bool,
    pub light_code: bool,
    pub serif: bool,
    css: &'static str,
}

const PLAIN: Theme = Theme { name: "", vars: SHEET, tint: "", night: false, paper: false, light_code: false, serif: false, css: "" };

pub const THEMES: [Theme; 13] = [
    PLAIN,
    Theme {
        name: "docs",
        light_code: true,
        css: "«h1»{font-size:2.125em;letter-spacing:-.03em}«h2»{margin-top:2.6em;padding-top:1.4em;border-top:1px solid var(--ps-line);font-size:1.4em}SELF>h2:first-child{padding-top:0;border:0}«h3»{font-size:1.125em}«a»{text-decoration:none;box-shadow:inset 0 -1px color-mix(in srgb,var(--ps-a) 45%,transparent)}«a:hover»{box-shadow:inset 0 -2px var(--ps-a)}«li»{margin-block:.4em}«blockquote»{border-inline-start-width:3px;font-style:normal}",
        ..PLAIN
    },
    Theme {
        name: "article",
        serif: true,
        css: "SELF{--ps-gap:1.45em;font-size:1.125em;line-height:1.75}«h1,h2,h3,h4»{font-family:var(--ps-sans);letter-spacing:-.025em}«h1»{font-size:2.35em;line-height:1.08}«h2»{font-size:1.5em;font-weight:700}«blockquote»{border-inline-start:3px solid var(--ps-ink);color:var(--ps-ink)}«a»{color:inherit;text-decoration-color:var(--ps-a)}«figcaption»{text-align:center;font-family:var(--ps-sans)}«pre,code,table»{font-size:.8em}",
        ..PLAIN
    },
    Theme {
        name: "news",
        vars: "[--ps-ink:#121212] [--ps-text:#333] [--ps-dim:#5a5a5a] [--ps-line:#dcdcdc] [--ps-wash:#f5f5f5] [--ps-paper:#fff] [--ps-k:78%] dark:[--ps-ink:#fff] dark:[--ps-text:#d4d4d4] dark:[--ps-dim:#a3a3a3] dark:[--ps-line:#3a3a3a] dark:[--ps-wash:#1f1f1f] dark:[--ps-paper:#121212] dark:[--ps-k:62%]",
        serif: true,
        css: "SELF{font-size:1.09em;line-height:1.65}«h1»{font-size:2.6em;font-weight:800;line-height:1.05;letter-spacing:-.025em;padding-bottom:.45em;border-bottom:4px double var(--ps-ink)}«h1+p»{font-size:1.2em;line-height:1.45;color:var(--ps-dim)}«h2»{font-size:1.35em;font-weight:800}«h3»{font-style:italic}«blockquote»{margin-inline:0;padding:1em 0;border:0;border-block:1px solid var(--ps-ink);font-size:1.35em;line-height:1.35;text-align:center;color:var(--ps-ink)}«a»{color:var(--ps-ink);text-decoration-thickness:1px}«figcaption»{padding-bottom:.6em;border-bottom:1px solid var(--ps-line);text-align:start;font-family:var(--ps-sans)}«hr»{border-top:1px solid var(--ps-ink);width:5em;margin-inline:auto}",
        ..PLAIN
    },
    Theme {
        name: "book",
        vars: "[--ps-ink:#2b2119] [--ps-text:#3d3229] [--ps-dim:#75675a] [--ps-line:rgb(70_50_30/0.2)] [--ps-wash:rgb(70_50_30/0.07)] [--ps-paper:#fdf9f0] [--ps-k:78%] dark:[--ps-ink:#f1e7d8] dark:[--ps-text:#d5c9b8] dark:[--ps-dim:#a8998a] dark:[--ps-line:rgb(240_220_190/0.2)] dark:[--ps-wash:rgb(240_220_190/0.08)] dark:[--ps-paper:#1b1613] dark:[--ps-k:60%]",
        serif: true,
        css: "SELF{font-size:1.1em;line-height:1.75;hyphens:auto;hanging-punctuation:first last;font-variant-numeric:oldstyle-nums}WIDE{SELF{text-align:justify}}«h1,h2»{text-align:center;font-weight:500;letter-spacing:.01em;hyphens:none}«h1»{font-size:2.2em;margin-bottom:1.6em}«h2»{margin-block:3em 1.6em;font-variant-caps:small-caps;font-size:1.45em}«h3,h4»{font-style:italic;font-weight:500;hyphens:none;text-align:start}«p»{margin-block:0}«p+p»{text-indent:1.6em}«:not(p)+p»{margin-top:1em}«blockquote»{border:0;padding-inline:2em;font-size:.95em}«hr»{border:0;height:auto;text-align:center;margin-block:2em}«hr»::before{content:'\\2766';color:var(--ps-dim);font-size:1.25em}«a»{color:inherit;text-decoration-color:var(--ps-a);text-decoration-thickness:1px}",
        ..PLAIN
    },
    Theme {
        name: "notion",
        vars: "[--ps-ink:#37352f] [--ps-text:#37352f] [--ps-dim:#73716b] [--ps-line:rgb(55_53_47/0.14)] [--ps-wash:rgb(135_131_120/0.13)] [--ps-paper:#fff] [--ps-k:78%] dark:[--ps-ink:#f0efed] dark:[--ps-text:#dcdbd9] dark:[--ps-dim:#9b9a97] dark:[--ps-line:rgb(255_255_255/0.12)] dark:[--ps-wash:rgb(255_255_255/0.08)] dark:[--ps-paper:#191919] dark:[--ps-k:62%]",
        light_code: true,
        css: "SELF{--ps-gap:.55em;line-height:1.6}«h1»{font-size:1.9em;font-weight:700;margin-bottom:.35em}«h2»{font-size:1.5em;margin-block:1.5em .3em}«h3»{font-size:1.2em;margin-block:1.2em .25em}«li»{margin-block:.2em}«a»{color:inherit;opacity:.85;text-decoration-color:var(--ps-dim)}«blockquote»{margin-inline:0;border-inline-start:3px solid var(--ps-ink);font-style:normal}«:not(pre)>code»{color:color-mix(in srgb,#eb5757 88%,var(--ps-ink));background:var(--ps-wash)}«hr»{margin-block:1em}",
        ..PLAIN
    },
    Theme {
        name: "github",
        vars: "[--ps-ink:#1f2328] [--ps-text:#1f2328] [--ps-dim:#59636e] [--ps-line:#d1d9e0] [--ps-wash:#818b9824] [--ps-paper:#fff] [--ps-k:100%] dark:[--ps-ink:#f0f6fc] dark:[--ps-text:#f0f6fc] dark:[--ps-dim:#9198a1] dark:[--ps-line:#3d444d] dark:[--ps-wash:#656c7640] dark:[--ps-paper:#0d1117] dark:[--ps-k:100%]",
        tint: "[--ps-h:#0969da] dark:[--ps-h:#4493f8]",
        light_code: true,
        css: "SELF{--ps-gap:1em;line-height:1.55}«h1,h2»{padding-bottom:.3em;border-bottom:1px solid var(--ps-line);letter-spacing:0}«h1»{font-size:2em;font-weight:600}«h2»{font-size:1.5em}«h1,h2,h3,h4,h5,h6»{margin-block:1.5rem 1rem}«h6»{color:var(--ps-dim)}«li»{margin-block:.25em}«a»{text-decoration:none}«a:hover»{text-decoration:underline}«blockquote»{margin-inline:0;border-inline-start:.25em solid var(--ps-line);color:var(--ps-dim);font-style:normal}«hr»{height:.25em;border:0;background:var(--ps-line);margin-block:1.5em}«table»{width:max-content;max-width:100%}«th,td»{border:1px solid var(--ps-line);padding:.4em .8em}«tbody tr:nth-child(2n)»{background:var(--ps-wash)}",
        ..PLAIN
    },
    Theme {
        name: "terminal",
        vars: "[--ps-ink:#a7f3d0] [--ps-text:#c7d6cd] [--ps-dim:#86a093] [--ps-line:rgb(167_243_208/0.22)] [--ps-wash:rgb(167_243_208/0.1)] [--ps-paper:#08110d] [--ps-k:80%]",
        tint: "[--ps-h:#34d399]",
        night: true,
        paper: true,
        css: "SELF{font-family:var(--ps-mono);font-size:.9em;line-height:1.75}«h1,h2,h3,h4»{font-size:1.1em;font-weight:700;letter-spacing:0}«h1»{font-size:1.5em}«h1»::before{content:'# ';color:var(--ps-dim)}«h2»::before{content:'## ';color:var(--ps-dim)}«h3»::before{content:'### ';color:var(--ps-dim)}«h4»::before{content:'#### ';color:var(--ps-dim)}«ul»{list-style:'- '}«blockquote»{border-inline-start:2px solid var(--ps-dim);font-style:normal}«pre»{border:1px solid var(--ps-line);background:#0003}«hr»{border-top-style:dashed}",
        ..PLAIN
    },
    Theme {
        name: "letter",
        vars: "[--ps-ink:#29241f] [--ps-text:#3f3831] [--ps-dim:#776b5f] [--ps-line:rgb(90_70_50/0.18)] [--ps-wash:rgb(90_70_50/0.07)] [--ps-paper:#fffdf8] [--ps-k:80%] dark:[--ps-ink:#f3ece2] dark:[--ps-text:#d9cfc2] dark:[--ps-dim:#a89b8c] dark:[--ps-line:rgb(240_220_190/0.16)] dark:[--ps-wash:rgb(240_220_190/0.07)] dark:[--ps-paper:#211c18] dark:[--ps-k:62%]",
        serif: true,
        paper: true,
        css: "SELF{font-size:1.06em;line-height:1.8}«h1,h2,h3»{font-weight:500;font-style:italic}«h1»{font-size:1.9em}«hr»{width:4em;margin-inline:auto}",
        ..PLAIN
    },
    Theme {
        name: "academic",
        serif: true,
        light_code: true,
        css: "SELF{--ps-gap:.9em;line-height:1.6;hyphens:auto}WIDE{SELF{text-align:justify}}«h1»{text-align:center;font-size:1.9em;font-weight:600;line-height:1.2;hyphens:none}«h1+p»{text-align:center;font-style:italic;color:var(--ps-dim)}«h2,h3,h4»{hyphens:none;text-align:start}«h2»{font-size:1.2em;font-weight:700}«h3»{font-size:1.05em;font-style:italic;font-weight:600}«blockquote»{border:0;padding-inline:2.5em;font-size:.95em;font-style:normal}«table»{border-block:2px solid var(--ps-ink)}«th»{border-bottom:1px solid var(--ps-ink)}«td»{border:0;padding-block:.3em}«figcaption»{text-align:center}",
        ..PLAIN
    },
    Theme {
        name: "magazine",
        serif: true,
        css: "SELF{line-height:1.7}«h1»{font-size:clamp(2.6em,9cqi,4.6em);font-weight:800;line-height:.96;letter-spacing:-.045em;margin-bottom:.35em}«h1+p»{font-size:1.4em;line-height:1.35;color:var(--ps-ink);margin-bottom:1.6em}«h2»{font-size:1.7em;font-weight:800;letter-spacing:-.03em;color:var(--ps-a)}«h3»{font-family:var(--ps-sans);font-size:.8em;font-weight:700;letter-spacing:.12em;text-transform:uppercase}«blockquote»{margin:.9em 0;padding:.6em 0 0;border:0;border-top:5px solid var(--ps-a);font-size:1.6em;line-height:1.2;font-weight:700;font-style:normal;letter-spacing:-.02em;color:var(--ps-ink);text-wrap:balance;break-inside:avoid}«img»{border-radius:0}",
        ..PLAIN
    },
    Theme {
        name: "compact",
        light_code: true,
        css: "SELF{--ps-gap:.6em;font-size:.875em;line-height:1.5}«h1»{font-size:1.5em}«h2»{font-size:1.2em;margin-block:1.3em .4em}«h3,h4,h5,h6»{font-size:1em;margin-block:1em .3em}«li»{margin-block:.15em}«th,td»{padding-block:.3em}«pre»{padding:.7em .9em}«hr»{margin-block:1.2em}",
        ..PLAIN
    },
    Theme {
        name: "legal",
        serif: true,
        css: "SELF{--ps-gap:.9em;line-height:1.65;hyphens:auto}WIDE{SELF{text-align:justify}}«h1»{text-align:center;font-size:1.5em;letter-spacing:.02em;text-transform:uppercase}«h2,h3»{font-size:1em;font-weight:700;letter-spacing:.02em;text-align:start}«h2»{text-transform:uppercase}«ol»{list-style:none;counter-reset:ps-law;padding-inline-start:0}«ol>li»{counter-increment:ps-law;position:relative;padding-inline-start:3.4em}«ol>li»::before{content:counters(ps-law,'.') '.';position:absolute;inset-inline-start:0;font-variant-numeric:tabular-nums}«ol ol>li»{padding-inline-start:3.4em}«a»{color:inherit}",
        ..PLAIN
    },
];

const GO: &str = "@media screen and (prefers-reduced-motion:no-preference)";

const BASE: &str = ".ot-ps-o{--ps-a:color-mix(in srgb,var(--ps-h) var(--ps-k),var(--ps-ink));--ps-sans:ui-sans-serif,system-ui,-apple-system,'Segoe UI',sans-serif;--ps-mono:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;--ps-serif:ui-serif,'New York',Charter,Georgia,Cambria,'Times New Roman',serif;--ps-gap:1.25em;position:relative;min-width:0;width:100%;color:var(--ps-text)}\
.ot-ps{min-width:0;width:100%;max-width:var(--ps-measure,65ch);text-wrap:pretty;overflow-wrap:break-word}.ot-ps-o[data-ps-mid] .ot-ps{margin-inline:auto}.ot-ps-o[data-ps-wide] .ot-ps{max-width:none}\
.ot-ps ::selection{background:color-mix(in srgb,var(--ps-h) 28%,transparent)}\
«h1,h2,h3,h4,h5,h6»{color:var(--ps-ink);font-weight:600;line-height:1.35;text-wrap:balance;scroll-margin-top:6rem;break-after:avoid}\
«h1»{margin:0 0 .65em;font-size:2.25em;font-weight:700;line-height:1.1;letter-spacing:-.025em}«h2»{margin:2em 0 .7em;font-size:1.5em;line-height:1.3;letter-spacing:-.015em}«h3»{margin:1.6em 0 .6em;font-size:1.25em}«h4»{margin:1.5em 0 .5em;font-size:1em}«h5»{margin:1.5em 0 .5em;font-size:.9em}«h6»{margin:1.5em 0 .5em;font-size:.85em;color:var(--ps-dim)}\
«p»{margin-block:var(--ps-gap)}«strong,b,dt,legend,summary»{font-weight:600;color:var(--ps-ink)}«a strong,a b,a code»{color:inherit}\
«a»{color:var(--ps-a);font-weight:500;text-decoration:underline;text-decoration-color:color-mix(in srgb,var(--ps-a) 40%,transparent);text-underline-offset:.22em;overflow-wrap:anywhere;transition:text-decoration-color .2s,background-size .3s}«a:hover»{text-decoration-color:currentColor}«a:active»{opacity:.75}«a:focus-visible,summary:focus-visible,pre:focus-visible»{outline:2px solid var(--ps-a);outline-offset:3px;border-radius:.2em}\
«ul,ol»{margin-block:var(--ps-gap);padding-inline-start:1.6em}«ul»{list-style:disc}«ul ul»{list-style:circle}«ul ul ul»{list-style:square}«ol»{list-style:decimal}«ol ol»{list-style:lower-alpha}«ol ol ol»{list-style:lower-roman}«li»{margin-block:.5em;padding-inline-start:.3em}«li»::marker{color:var(--ps-dim);font-variant-numeric:tabular-nums}«li>ul,li>ol»{margin-block:.5em}«li>p»{margin-block:.75em}\
«code»{padding:.15em .4em;border-radius:.375em;background:var(--ps-wash);color:var(--ps-ink);font-family:var(--ps-mono);font-size:.875em;box-decoration-break:clone;-webkit-box-decoration-break:clone}\
«pre»{--ps-cb:#0c0a09;--ps-cl:#f5f5f4;margin-block:1.6em;padding:1.1em 1.25em;overflow-x:auto;border-radius:.75rem;background:var(--ps-cb);color:var(--ps-cl);font-family:var(--ps-mono);font-size:.875em;line-height:1.7;box-shadow:0 0 0 1px rgb(255 255 255/.1);tab-size:4;overflow-wrap:normal;text-align:start;hyphens:none}«pre code»{padding:0;background:none;color:inherit;font-size:1em}\
«blockquote»{margin:1.6em 0;padding-inline-start:1.1em;border-inline-start:4px solid var(--ps-a);font-style:italic;color:color-mix(in srgb,var(--ps-ink) 88%,var(--ps-dim))}«blockquote blockquote»{margin-block:1em;border-color:var(--ps-line)}«blockquote cite,blockquote footer»{display:block;margin-top:.7em;font-size:.875em;font-style:normal;color:var(--ps-dim)}\
«hr»{margin-block:2.6em;border:0;border-top:1px solid var(--ps-line);overflow:visible}\
«small,figcaption,caption»{font-size:.875em;color:var(--ps-dim)}«sup,sub»{font-size:.72em;line-height:0;position:relative;vertical-align:baseline}«sup»{top:-.5em}«sub»{bottom:-.25em}«del,s»{color:var(--ps-dim);text-decoration-thickness:1px}«ins»{text-decoration-color:#16a34a;text-decoration-thickness:2px;text-underline-offset:.2em}«abbr[title]»{text-decoration:underline dotted;cursor:help}«var»{font-family:var(--ps-serif);font-style:italic}«q»{font-style:italic}«math»{font-size:1.1em}\
«h1+h2,h2+h3,h3+h4»{margin-top:.8em}\
@media print{.ot-ps-o{color:#000}.ot-ps-tools,.ot-ps-bar,.ot-ps-more{display:none!important}«a[href^=http]»::after{content:' (' attr(href) ')';font-size:.8em;overflow-wrap:anywhere}«pre»{white-space:pre-wrap;background:none;color:#000;border:1px solid #999}«img,pre,table,blockquote,figure»{break-inside:avoid}«p,li»{orphans:3;widows:3}}";

const TRIM: &str = ".ot-ps>:first-child,«li>:first-child,blockquote>:first-child,dd>:first-child,td>:first-child,figure>:first-child,.ot-ps-call>:first-child»{margin-top:0}.ot-ps>:last-child,«li>:last-child,blockquote>:last-child,dd>:last-child,td>:last-child,figure>:last-child,details>:last-child,.ot-ps-call>:last-child»{margin-bottom:0}.ot-ps:is(:lang(ar),:lang(fa),:lang(ur),:lang(he)) :is(em,blockquote,q,var,h1,h2,h3){font-style:normal}";
const TAGS: [&str; 7] = ["mark", "kbd", "dl", "media", "table", "details", "form"];

const BLOCKS: [(&str, &str, &str); 34] = [
    ("mark", "", "«mark»{padding:.08em .22em;border-radius:.25em;background:linear-gradient(100deg,color-mix(in srgb,#facc15 30%,transparent),color-mix(in srgb,#facc15 55%,transparent) 8%,color-mix(in srgb,#facc15 38%,transparent));color:var(--ps-ink);box-decoration-break:clone;-webkit-box-decoration-break:clone}"),
    ("kbd", "", "«kbd,samp»{font-family:var(--ps-mono);font-size:.82em}«kbd»{display:inline-block;padding:.12em .5em;border:1px solid var(--ps-line);border-bottom-width:3px;border-radius:.4em;background:var(--ps-paper);color:var(--ps-ink);line-height:1.4;box-shadow:0 1px 2px rgb(0 0 0/.06)}"),
    ("dl", "", "«dl»{margin-block:var(--ps-gap)}«dt»{margin-top:1em}«dd»{margin:.25em 0 0;padding-inline-start:1.1em;border-inline-start:2px solid var(--ps-line)}"),
    (
        "media",
        "",
        "«img,video,iframe,svg:not([aria-hidden])»{max-width:100%}«img,video»{height:auto;margin-block:2em;border-radius:.75rem}«iframe»{width:100%;aspect-ratio:16/9;height:auto;margin-block:2em;border:0;border-radius:.75rem}«p>img»{display:inline-block;margin-block:.2em;vertical-align:middle}«p>img:only-child»{display:block;margin-block:.8em}\
«figure»{margin:2em 0}«figure>img,figure>video,figure>pre,figure>table»{margin-block:0;width:100%}«figcaption»{margin-top:.8em;line-height:1.5}",
    ),
    (
        "table",
        "",
        ".ot-ps-roll{margin-block:2em;overflow-x:auto;max-width:100%;border-radius:.25rem}.ot-ps-roll:focus-visible{outline:2px solid var(--ps-a);outline-offset:3px}«table»{width:100%;margin-block:2em;border-collapse:collapse;font-size:.9em;line-height:1.55;text-align:start}.ot-ps-roll>table{margin:0}«caption»{padding-bottom:.7em;text-align:start}\
«th»{padding:.6em .9em;border-bottom:2px solid var(--ps-line);font-weight:600;text-align:start;vertical-align:bottom;color:var(--ps-ink)}«td»{padding:.6em .9em;border-bottom:1px solid var(--ps-line);vertical-align:top;font-variant-numeric:tabular-nums}«th:first-child,td:first-child»{padding-inline-start:0}«th:last-child,td:last-child»{padding-inline-end:0}«tfoot td»{border-bottom:0;font-weight:600;color:var(--ps-ink)}\
«th,td»{min-width:6.5em;overflow-wrap:normal}.ot-ps [data-ps-al=center]{text-align:center}.ot-ps [data-ps-al=right]{text-align:end}.ot-ps [data-ps-al=left]{text-align:start}",
    ),
    ("striped", "", ".ot-ps[data-ps-on~=striped] tbody tr:nth-child(odd){background:var(--ps-wash)}.ot-ps[data-ps-on~=striped] :is(th,td){border-bottom-color:transparent;padding-inline:.9em}.ot-ps[data-ps-on~=striped] tr>:first-child{border-radius:.5em 0 0 .5em}.ot-ps[data-ps-on~=striped] tr>:last-child{border-radius:0 .5em .5em 0}"),
    (
        "details",
        "",
        "«details»{margin-block:var(--ps-gap);padding:.8em 1.1em;border:1px solid var(--ps-line);border-radius:.75rem}«summary»{cursor:pointer;list-style-position:outside;margin-inline-start:1.1em}«details[open]>summary»{margin-bottom:.8em}",
    ),
    ("form", "", "«fieldset»{margin-block:var(--ps-gap);padding:1em 1.2em;border:1px solid var(--ps-line);border-radius:.75rem}«legend»{padding-inline:.4em}"),
    (
        "code",
        "",
        ".ot-ps-code{position:relative;margin-block:1.6em;border-radius:.75rem;overflow:hidden;font-size:1em;text-align:start;background:var(--ps-cb);color:var(--ps-cl);box-shadow:0 0 0 1px var(--ps-ce);--ps-cb:#0c0a09;--ps-cl:#f5f5f4;--ps-ce:rgb(255 255 255/.12);--ps-ct:#a8a29e}.ot-ps-code>pre{margin:0;border:0;border-radius:0;background:none;color:inherit;box-shadow:none}.ot-ps-code>pre:focus-visible{outline-offset:-3px;border-radius:.75rem}\
.ot-ps-code[data-ps-lit]{--ps-cb:color-mix(in srgb,var(--ps-ink) 4%,var(--ps-paper));--ps-cl:var(--ps-ink);--ps-ce:var(--ps-line);--ps-ct:var(--ps-dim)}\
.ot-ps-cap{display:flex;align-items:center;justify-content:space-between;gap:1rem;min-height:2.5rem;padding:.3rem .5rem .3rem 1.1rem;border-bottom:1px solid var(--ps-ce);font:500 .78rem/1.4 var(--ps-mono);color:var(--ps-ct)}.ot-ps-cap>span{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-ps-row{display:block;min-height:1.7em}.ot-ps-row[data-ps-say=add]{background:rgb(34 197 94/.16)}.ot-ps-row[data-ps-say=cut]{background:rgb(239 68 68/.16)}@media print{.ot-ps-copy{display:none!important}.ot-ps-code,.ot-ps-code *{background:none;color:#000}}",
    ),
    (
        "copy",
        "@keyframes ot-ps-done{from{scale:.5;opacity:0}}",
        ".ot-ps-copy{display:inline-flex;align-items:center;gap:.35rem;height:2rem;padding:0 .65rem;border:0;border-radius:.5rem;background:none;color:inherit;font:500 .75rem/1 var(--ps-sans);cursor:pointer;transition:background .15s,color .15s,scale .15s}.ot-ps-copy:hover{background:color-mix(in srgb,var(--ps-cl) 12%,transparent);color:var(--ps-cl)}.ot-ps-copy:active{scale:.95}.ot-ps-copy:focus-visible{outline:2px solid currentColor;outline-offset:-2px}.ot-ps-copy svg{width:.9rem;height:.9rem}.ot-ps-copy[data-ps-done]{color:var(--ps-ok)}.ot-ps-code{--ps-ok:#4ade80}.ot-ps-code[data-ps-lit]{--ps-ok:color-mix(in srgb,#16a34a 75%,var(--ps-ink))}MOVES{.ot-ps-copy[data-ps-done] svg{animation:ot-ps-done .4s linear(0,.3 12%,.8 26%,1.08 42%,1)}}",
    ),
    (
        "tasks",
        "",
        "«ul.ot-ps-tasks»{list-style:none;padding-inline-start:.1em}.ot-ps-task{display:flex;gap:.65em;padding:0}.ot-ps-task>div{flex:1;min-width:0}.ot-ps-task>div>:first-child{margin-top:0}.ot-ps-task>div>:last-child{margin-bottom:0}.ot-ps-tick{flex:none;display:grid;place-items:center;width:1.15em;height:1.15em;margin-top:calc((1lh - 1.15em)/2);border:1.5px solid var(--ps-dim);border-radius:.34em;color:transparent}.ot-ps-tick[data-ps-done]{border-color:var(--ps-a);background:var(--ps-a);color:var(--ps-paper)}.ot-ps-tick svg{width:.8em;height:.8em}.ot-ps-task[data-ps-done]>div{color:var(--ps-dim)}",
    ),
    (
        "callout",
        "@keyframes ot-ps-open{from{opacity:0;translate:0 -.3em}}",
        ".ot-ps-call{--c:#2563eb;--c-t:color-mix(in srgb,var(--c) var(--ps-k),var(--ps-ink));margin-block:1.6em;padding:.95em 1.15em;border:1px solid color-mix(in srgb,var(--c) 26%,transparent);border-inline-start:4px solid var(--c);border-radius:.6rem;background:color-mix(in srgb,var(--c) 7%,transparent);text-align:start}.ot-ps-call[data-ps-k=tip]{--c:#16a34a}.ot-ps-call[data-ps-k=important]{--c:#7c3aed}.ot-ps-call[data-ps-k=warning]{--c:#d97706}.ot-ps-call[data-ps-k=caution]{--c:#dc2626}\
.ot-ps-call>.ot-ps-say{display:flex;align-items:center;gap:.55em;margin:0;font-weight:600;font-size:.95em;color:var(--c-t);text-indent:0}.ot-ps-say svg{flex:none;width:1.15em;height:1.15em}.ot-ps-say+*{margin-top:.5em!important}.ot-ps-call :is(ul,ol,p){margin-block:.6em}summary.ot-ps-say{cursor:pointer;list-style:none}summary.ot-ps-say::-webkit-details-marker{display:none}summary.ot-ps-say::after{content:'';flex:none;width:.5em;height:.5em;margin-inline-start:auto;border:solid;border-width:0 2px 2px 0;rotate:45deg;translate:0 -.1em;transition:rotate .2s}[open]>summary.ot-ps-say::after{rotate:225deg;translate:0 .15em}MOVES{details.ot-ps-call[open]>:not(summary){animation:ot-ps-open .3s ease-out}}",
    ),
    (
        "notes",
        "@keyframes ot-ps-hit{from{background:color-mix(in srgb,var(--ps-h) 35%,transparent)}}",
        ".ot-ps-ref{scroll-margin-top:7rem}.ot-ps-ref a{padding:.35em .3em;font-weight:600;text-decoration:none;font-variant-numeric:tabular-nums}.ot-ps-ref a:hover{text-decoration:underline}.ot-ps-ref:target a{border-radius:.3em;background:color-mix(in srgb,var(--ps-h) 25%,transparent)}.ot-ps-notes{margin-top:3em;padding-top:1.4em;border-top:1px solid var(--ps-line);font-size:.875em;line-height:1.6;text-align:start}.ot-ps-notes ol{margin:0}.ot-ps-notes li{scroll-margin-top:7rem;border-radius:.3em}.ot-ps-back{margin-inline-start:.4em;text-decoration:none!important}.ot-ps-notes li:target{background:color-mix(in srgb,var(--ps-h) 10%,transparent)}MOVES{.ot-ps-notes li:target{animation:ot-ps-hit 1.4s ease-out}}",
    ),
    (
        "hash",
        "",
        ".ot-ps-hash{margin-inline-start:.35em;padding-inline:.15em;font-weight:400!important;color:var(--ps-dim)!important;text-decoration:none!important;opacity:0;transition:opacity .15s}:is(h1,h2,h3,h4,h5,h6):hover>.ot-ps-hash,.ot-ps-hash:focus-visible{opacity:1}@media (hover:none){.ot-ps-hash{opacity:.55}}@media print{.ot-ps-hash{display:none}}",
    ),
    (
        "numbered",
        "",
        ".ot-ps[data-ps-on~=numbered]{counter-reset:ps-a ps-b ps-c}[data-ps-on~=numbered] :where(h2){counter-increment:ps-a;counter-set:ps-b 0 ps-c 0}[data-ps-on~=numbered] :where(h3){counter-increment:ps-b;counter-set:ps-c 0}[data-ps-on~=numbered] :where(h4){counter-increment:ps-c}[data-ps-on~=numbered] :is(h2,h3,h4)::before{margin-inline-end:.6em;color:var(--ps-a);font-weight:500;font-variant-numeric:tabular-nums}[data-ps-on~=numbered] h2::before{content:counter(ps-a) '.'}[data-ps-on~=numbered] h3::before{content:counter(ps-a) '.' counter(ps-b)}[data-ps-on~=numbered] h4::before{content:counter(ps-a) '.' counter(ps-b) '.' counter(ps-c)}",
    ),
    ("dropcap", "", ".ot-ps[data-ps-on~=dropcap]>p:first-of-type{text-indent:0}.ot-ps[data-ps-on~=dropcap]>p:first-of-type::first-letter{float:left;float:inline-start;margin:.06em .1em 0 0;font-family:var(--ps-serif);font-size:4.5em;font-weight:700;line-height:.76;color:var(--ps-a)}.ot-ps[data-ps-on~=dropcap]>p:first-of-type{min-height:3lh}"),
    ("lead", "", ".ot-ps[data-ps-on~=lead]>p:first-of-type,.ot-ps .lead{font-size:1.25em;line-height:1.6;color:var(--ps-ink)}"),
    ("justify", "", ".ot-ps[data-ps-on~=justify]{text-align:justify;hyphens:auto}.ot-ps[data-ps-on~=justify] :is(h1,h2,h3,h4,h5,h6){text-align:start;hyphens:none}"),
    ("hyphens", "", ".ot-ps[data-ps-on~=hyphens]{hyphens:auto}.ot-ps[data-ps-on~=hyphens] :is(h1,h2,h3,h4,h5,h6){hyphens:none}"),
    ("leading", "", ".ot-ps[data-ps-on~=leading]{line-height:var(--ps-lead)}"),
    (
        "columns",
        "",
        ".ot-ps-o{container:ot-ps/inline-size}.ot-ps[data-ps-on~=columns]{max-width:none}@container ot-ps (min-width:34rem){.ot-ps[data-ps-on~=columns]{columns:var(--ps-cols) 14rem;column-gap:2.5em;column-rule:1px solid var(--ps-line)}.ot-ps[data-ps-on~=columns]>:is(h1,h1+p,.ot-ps-full){column-span:all}}.ot-ps[data-ps-on~=columns]>:is(figure,pre,table,blockquote,.ot-ps-code,.ot-ps-roll,.ot-ps-call){break-inside:avoid}",
    ),
    ("query", "", ".ot-ps-o{container:ot-ps/inline-size}"),
    (
        "breakout",
        "",
        ".ot-ps[data-ps-on~=breakout]{max-width:none}.ot-ps[data-ps-on~=breakout]>*{max-width:var(--ps-measure,65ch);margin-inline:auto}.ot-ps[data-ps-on~=breakout]>:is(figure,img,video,iframe,pre,table,.ot-ps-code,.ot-ps-roll,.ot-ps-wide){max-width:calc(var(--ps-measure,65ch) + 14rem)}.ot-ps[data-ps-on~=breakout]>.ot-ps-full{max-width:none}",
    ),
    ("external", "", ".ot-ps[data-ps-on~=external] a[href^=http]:not(:has(img))::after{content:'\\2197';content:'\\2197'/'';display:inline-block;margin-inline-start:.15em;font-size:.8em;text-decoration:none;translate:0 -.1em}"),
    (
        "focus",
        "@keyframes ot-ps-near{0%,100%{opacity:.3}24%,76%{opacity:1}}",
        "@supports (animation-timeline:view()){MOVES{.ot-ps[data-ps-on~=focus]>*{animation:ot-ps-near linear both;animation-timeline:view()}.ot-ps[data-ps-on~=focus]>:is(:hover,:focus-within){animation:none}}}",
    ),
    (
        "toc",
        "",
        ".ot-ps-o{container:ot-ps/inline-size}.ot-ps-in{display:grid;gap:1.75rem}.ot-ps-toc{min-width:0;font:400 .875rem/1.5 var(--ps-sans);text-align:start}.ot-ps-toc>p{margin:0 0 .6rem;font-weight:600;color:var(--ps-ink)}.ot-ps-toc ol{list-style:none;margin:0;padding:0;border-inline-start:1px solid var(--ps-line);max-height:18rem;overflow-y:auto;overscroll-behavior:contain}.ot-ps-toc li{margin:0}\
.ot-ps-toc a{display:block;margin-inline-start:-1px;padding:.32rem .9rem;border-inline-start:2px solid transparent;color:var(--ps-dim);text-decoration:none;overflow-wrap:anywhere;transition:color .15s,border-color .2s}.ot-ps-toc a:hover{color:var(--ps-ink)}.ot-ps-toc a:focus-visible{outline:2px solid var(--ps-a);outline-offset:-2px;border-radius:.3rem}.ot-ps-toc [data-ps-in=\"1\"]{padding-inline-start:1.8rem}.ot-ps-toc [data-ps-in=\"2\"]{padding-inline-start:2.7rem}\
.ot-ps-toc ol{scroll-target-group:auto}.ot-ps-toc a:target-current{border-color:var(--ps-a);color:var(--ps-a);font-weight:500}\
@container ot-ps (min-width:44rem){.ot-ps-in:not([data-ps-at=top]){grid-template-columns:minmax(0,1fr) clamp(11rem,24cqi,15rem);gap:clamp(2rem,5cqi,4rem);align-items:start}.ot-ps-in:not([data-ps-at=top])>.ot-ps-toc{order:1;position:sticky;top:var(--ps-top,5.5rem)}.ot-ps-in[data-ps-at=left]{grid-template-columns:clamp(11rem,24cqi,15rem) minmax(0,1fr)}.ot-ps-in[data-ps-at=left]>.ot-ps-toc{order:0}.ot-ps-in:not([data-ps-at=top]) .ot-ps-toc ol{max-height:calc(100vh - 11rem)}}",
    ),
    (
        "progress",
        "@keyframes ot-ps-read{from{scale:0 1}}",
        ".ot-ps-bar{display:none}@supports (animation-timeline:view()){@media screen{.ot-ps-o{view-timeline:--ot-ps block}.ot-ps-bar{display:block;position:sticky;top:var(--ps-bar,0px);z-index:10;height:3px;margin-bottom:-3px;border-radius:9px;background:var(--ps-a);transform-origin:left;animation:ot-ps-read linear both;animation-timeline:--ot-ps;animation-range:contain 0% contain 100%}.ot-ps-bar:dir(rtl){transform-origin:right}}}",
    ),
    (
        "fold",
        "",
        ".ot-ps-more{display:none}@supports selector(:has(a)){@media screen{.ot-ps-more{display:flex;width:fit-content;align-items:center;gap:.4rem;margin:1.1rem auto 0;padding:.45rem 1.05rem;border:1px solid var(--ps-line);border-radius:9999px;background:var(--ps-paper);color:var(--ps-ink);font:500 .875rem/1.4 var(--ps-sans);cursor:pointer;transition:border-color .15s,scale .15s}.ot-ps-more:hover{border-color:var(--ps-dim)}.ot-ps-more:active{scale:.97}.ot-ps-more:has(:focus-visible){outline:2px solid var(--ps-a);outline-offset:3px}\
.ot-ps-more input{position:absolute;width:1px;height:1px;margin:0;opacity:0;pointer-events:none}.ot-ps-more:has(:checked)>.ot-ps-m,.ot-ps-more:not(:has(:checked))>.ot-ps-l{display:none}\
.ot-ps-o:not(:has(.ot-ps-more :checked,.ot-ps :focus-visible,.ot-ps :target))>.ot-ps-fold{max-height:var(--ps-fold,18rem);-webkit-mask:linear-gradient(#000 calc(100% - 7rem),transparent);mask:linear-gradient(#000 calc(100% - 7rem),transparent)}.ot-ps-fold{overflow:clip;interpolate-size:allow-keywords;max-height:max-content}}}MOVES{.ot-ps-fold{transition:max-height .5s cubic-bezier(.3,.7,.1,1)}}",
    ),
    ("time", "", ".ot-ps-time{display:flex;align-items:center;gap:.4rem;margin:0 0 1.25rem;font:500 .875rem/1.4 var(--ps-sans);color:var(--ps-dim);column-span:all}.ot-ps-time svg{width:1rem;height:1rem}.ot-ps-time+*{margin-top:0}"),
    (
        "tools",
        "",
        ".ot-ps-tools{display:flex;flex-wrap:wrap;align-items:center;gap:.35rem .75rem;width:fit-content;max-width:100%;margin-bottom:1.5rem;padding:.3rem;border:1px solid var(--ps-line);border-radius:.85rem;background:var(--ps-paper);font:500 .8125rem/1 var(--ps-sans);color:var(--ps-text)}.ot-ps-o[data-ps-mid] .ot-ps-tools{margin-inline:auto}.ot-ps-tools>div{display:flex;gap:.15rem}.ot-ps-tools button{display:grid;place-items:center;min-width:2.25rem;height:2.25rem;padding:0 .6rem;border:0;border-radius:.6rem;background:none;color:inherit;font:inherit;cursor:pointer;transition:background .15s,scale .15s}.ot-ps-tools button:hover{background:var(--ps-wash)}.ot-ps-tools button:active{scale:.94}.ot-ps-tools button:focus-visible{outline:2px solid var(--ps-a);outline-offset:-1px}.ot-ps-tools button:disabled{opacity:.4;cursor:default}.ot-ps-tools [aria-pressed=true]{background:color-mix(in srgb,var(--ps-h) 16%,transparent);color:var(--ps-ink)}\
.ot-ps-dye{width:1.1rem;height:1.1rem;border-radius:50%;border:1px solid var(--ps-line)}.ot-ps-dye[data-ps-dye=auto]{background:linear-gradient(120deg,#fff 50%,#1c1917 50%)}.ot-ps-dye[data-ps-dye=paper]{background:#fff}.ot-ps-dye[data-ps-dye=sepia]{background:#f0dfbf}.ot-ps-dye[data-ps-dye=night]{background:#1c1917}\
.ot-ps[data-ps-zoom=\"-2\"]{zoom:.82}.ot-ps[data-ps-zoom=\"-1\"]{zoom:.9}.ot-ps[data-ps-zoom=\"1\"]{zoom:1.12}.ot-ps[data-ps-zoom=\"2\"]{zoom:1.25}.ot-ps[data-ps-zoom=\"3\"]{zoom:1.42}.ot-ps-o{transition:background .3s,color .3s}",
    ),
    ("paper", "", ".ot-ps-o[data-ps-paper]{max-width:calc(var(--ps-measure,65ch) + 6.5rem);padding:clamp(1.25rem,6%,3.25rem);border-radius:1rem;background:var(--ps-paper);box-shadow:0 0 0 1px var(--ps-line),0 1px 2px rgb(0 0 0/.05),0 18px 40px -24px rgb(0 0 0/.35)}.ot-ps-o[data-ps-paper]:is([data-ps-wide],:has(>.ot-ps-in)){max-width:none}.ot-ps-o[data-ps-paper][data-ps-mid]{margin-inline:auto}@media print{.ot-ps-o[data-ps-paper]{padding:0;box-shadow:none;background:none}}"),
    (
        "live",
        "@keyframes ot-ps-blink{50%{opacity:.15}}@keyframes ot-ps-new{from{opacity:0;translate:0 .4em}}",
        ".ot-ps-caret{display:inline-block;width:.5em;height:1.05em;margin-inline-start:.15em;border-radius:.12em;background:var(--ps-a);vertical-align:-.16em}MOVES{.ot-ps-caret{animation:ot-ps-blink 1s ease-in-out infinite}.ot-ps[aria-busy=true]>*{animation:ot-ps-new .35s ease-out}}@media print{.ot-ps-caret{display:none}}",
    ),
    (
        "links",
        "",
        ".ot-ps[data-ps-a=plain] :where(a:not(.not-prose *)){text-decoration:none}.ot-ps[data-ps-a=plain] a:hover{text-decoration:underline}.ot-ps[data-ps-a=marker] :where(a:not(.not-prose *)){color:var(--ps-ink);text-decoration:none;background:linear-gradient(color-mix(in srgb,var(--ps-h) 34%,transparent),color-mix(in srgb,var(--ps-h) 34%,transparent)) 0 92%/100% 38% no-repeat}.ot-ps[data-ps-a=marker] a:hover{background-size:100% 100%}.ot-ps[data-ps-a=sweep] :where(a:not(.not-prose *)){text-decoration:none;background:linear-gradient(currentColor,currentColor) 0 100%/0 1.5px no-repeat}.ot-ps[data-ps-a=sweep] a:is(:hover,:focus-visible){background-size:100% 1.5px}",
    ),
    (
        "rules",
        "",
        ".ot-ps[data-ps-hr] hr{border:0;height:auto;text-align:center;line-height:1}.ot-ps[data-ps-hr] hr::before{color:var(--ps-dim)}.ot-ps[data-ps-hr=dots] hr::before{content:'\\2022\\2002\\2022\\2002\\2022';font-size:1.1em}.ot-ps[data-ps-hr=stars] hr::before{content:'\\2217\\2003\\2217\\2003\\2217';font-size:1.3em}.ot-ps[data-ps-hr=leaf] hr::before{content:'\\2766';font-size:1.4em;color:var(--ps-a)}.ot-ps[data-ps-hr=fade] hr{height:1px;background:linear-gradient(90deg,transparent,var(--ps-dim),transparent)}.ot-ps[data-ps-hr=bold] hr{height:4px;width:3.5em;border-radius:9px;background:var(--ps-a)}.ot-ps[data-ps-hr=wave] hr{height:.6em;background:var(--ps-a);-webkit-mask:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='24' height='10'%3E%3Cpath d='M0 5q6-8 12 0t12 0' fill='none' stroke='%23000' stroke-width='2'/%3E%3C/svg%3E\") center/24px 10px repeat-x;mask:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='24' height='10'%3E%3Cpath d='M0 5q6-8 12 0t12 0' fill='none' stroke='%23000' stroke-width='2'/%3E%3C/svg%3E\") center/24px 10px repeat-x}",
    ),
];

fn within(css: &str, scope: &str) -> String {
    let mut out = String::with_capacity(css.len() * 2);
    for (at, piece) in css.split('«').enumerate() {
        match piece.split_once('»') {
            Some((names, rest)) if at > 0 => {
                out.push_str(&format!("{scope} :where(:is({names}):not(.not-prose,.not-prose *))"));
                out.push_str(rest);
            }
            _ => out.push_str(piece),
        }
    }
    out
}

pub fn sheet(names: &[&str], theme: &Theme) -> String {
    let outside: String = BLOCKS.iter().filter(|(name, ..)| names.contains(name)).map(|(_, outside, _)| *outside).collect();
    let part = |tags: bool| BLOCKS.iter().filter(|(name, ..)| names.contains(name) && TAGS.contains(name) == tags).map(|(.., inside)| *inside).collect::<String>();
    let first = within(&(BASE.to_string() + &part(true)), ":where(.ot-ps)");
    let own = format!(".ot-ps[data-ps={}]", theme.name);
    let second = within(&theme.css.replace("SELF", &own), &format!(":where({own})"));
    let third = within(&(TRIM.to_string() + &part(false)), ":where(.ot-ps)");
    format!("{outside}@layer components{{@layer ot-ps-a,ot-ps-b,ot-ps-c;@layer ot-ps-a{{{first}}}@layer ot-ps-b{{{second}}}@layer ot-ps-c{{{third}}}}}").replace("MOVES", GO).replace("WIDE", "@media (min-width:40rem)")
}
