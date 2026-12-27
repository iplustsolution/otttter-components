pub struct Scene {
    pub name: &'static str,
    pub html: &'static str,
    pub css: &'static str,
}

pub const SCENE: &str = ".ot-ld-s{position:relative;display:block;flex:none;width:1.5em;height:1em;line-height:1;direction:ltr;--t:2.8s;--l:color-mix(in srgb,currentColor 24%,var(--ld-p))}.ot-ld-s svg{display:block;width:100%;height:100%;overflow:visible}\
.ot-ld-s svg svg{overflow:hidden}.ot-ld-s .p{fill:var(--ld-p);stroke:color-mix(in srgb,currentColor 26%,var(--ld-p));stroke-width:1.5}.ot-ld-s .l{fill:var(--l)}.ot-ld-s .c{fill:currentColor}.ot-ld-s .w{fill:var(--ld-p)}\
.ot-ld-s .o{fill:none;stroke:currentColor;stroke-width:2.4;stroke-linecap:round;stroke-linejoin:round}\
.ot-ld-s g{transform-box:fill-box;transform-origin:center;--a:none;animation:var(--a) calc(var(--t)*var(--k,1)) var(--e,cubic-bezier(.4,0,.2,1)) calc(var(--t)*var(--d,0)) infinite}\
.ot-ld-end{position:absolute;right:.02em;bottom:-.04em;display:grid;place-items:center;width:.4em;height:.4em;border-radius:50%;background:var(--ld-p);color:currentColor;transition:scale .5s cubic-bezier(.34,1.7,.5,1),opacity .2s}.ot-ld-end svg{width:84%;height:84%}.ot-ld-end circle{fill:currentColor}.ot-ld-end path{fill:none;stroke:var(--ld-p);stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:1;stroke-dashoffset:1;transition:stroke-dashoffset .35s ease-out .15s}\
.ot-ld-s:not([data-ld-now=done],[data-ld-now=fail],[data-ld-now=pause])>.ot-ld-end{scale:0;opacity:0}.ot-ld-s[data-ld-now=done] .y,.ot-ld-s[data-ld-now=fail] .n,.ot-ld-s[data-ld-now=pause] .z{stroke-dashoffset:0}\
.ot-ld-s[data-ld-now=fail]>.ot-ld-end{color:#dc2626}.ot-ld-s[data-ld-now=done][data-ld-vivid]>.ot-ld-end{color:#059669}\
.ot-ld-s:is([data-ld-now=done],[data-ld-now=fail],[data-ld-now=pause]) g{animation:none}.ot-ld-s:is([data-ld-now=done],[data-ld-now=fail],[data-ld-now=pause])>svg{opacity:.55;transition:opacity .3s}\
@media (prefers-reduced-motion:reduce){.ot-ld-s g{animation:none}.ot-ld-s:not([data-ld-now=done],[data-ld-now=fail],[data-ld-now=pause])>svg{animation:ot-ld-rest 1.7s ease-in-out infinite alternate}.ot-ld-end,.ot-ld-end path{transition-duration:.01s;transition-delay:0s}}@media print{.ot-ld-s g{animation:none}}";

pub const END: &str = "<span class=\"ot-ld-end\"><svg viewBox=\"0 0 20 20\"><circle cx=\"10\" cy=\"10\" r=\"10\"/><path class=\"y\" pathLength=\"1\" d=\"M5.800 10.400l2.800 2.800l5.600-6.200\"/><path class=\"n\" pathLength=\"1\" d=\"M6.800 6.800l6.400 6.400M13.200 6.800l-6.400 6.400\"/><path class=\"z\" pathLength=\"1\" d=\"M7.700 6.800v6.400M12.300 6.800v6.400\"/></svg></span>";

pub const SCENES: &[Scene] = &[
    Scene {
        name: "chat",
        html: "<svg viewBox=\"0 0 96 64\"><g><path class=\"l\" d=\"M16 4h32a8 8 0 0 1 8 8v2a8 8 0 0 1-8 8H11a3 3 0 0 1-3-3v-7a8 8 0 0 1 8-8z\"/><rect class=\"c\" x=\"16\" y=\"11.500\" width=\"30\" height=\"3\" rx=\"1.500\" opacity=\".55\"/></g><g><path class=\"c\" d=\"M52 26h28a8 8 0 0 1 8 8v7a3 3 0 0 1-3 3H52a8 8 0 0 1-8-8v-2a8 8 0 0 1 8-8z\"/><rect class=\"w\" x=\"53\" y=\"33.500\" width=\"24\" height=\"3\" rx=\"1.500\" opacity=\".85\"/></g><g><path class=\"l\" d=\"M16 48h14a7 7 0 0 1 0 14H11a3 3 0 0 1-3-3v-3a8 8 0 0 1 8-8z\"/><g><circle class=\"c\" cx=\"16.500\" cy=\"55\" r=\"1.900\"/></g><g><circle class=\"c\" cx=\"22.500\" cy=\"55\" r=\"1.900\"/></g><g><circle class=\"c\" cx=\"28.500\" cy=\"55\" r=\"1.900\"/></g></g></svg>",
        css: "&{--t:4s}& svg>g:nth-child(1){--a:ot-ld-say-a;transform-origin:0 100%}& svg>g:nth-child(2){--a:ot-ld-say-b;transform-origin:100% 100%}& svg>g:nth-child(3){--a:ot-ld-say-c;transform-origin:0 100%}& g g{--a:ot-ld-nod;--k:.3}& g g:nth-child(3){--d:.045}& g g:nth-child(4){--d:.09}",
    },
    Scene {
        name: "map",
        html: "<svg viewBox=\"0 0 96 64\"><rect class=\"p\" x=\"10\" y=\"5\" width=\"76\" height=\"54\" rx=\"9\"/><svg x=\"11\" y=\"6\" width=\"74\" height=\"52\" viewBox=\"0 0 74 52\"><g><rect class=\"l\" x=\"4\" y=\"4\" width=\"20\" height=\"18\" rx=\"4\"/></g><g><rect class=\"l\" x=\"28\" y=\"4\" width=\"26\" height=\"10\" rx=\"4\"/></g><g><rect class=\"l\" x=\"58\" y=\"4\" width=\"12\" height=\"22\" rx=\"4\"/></g><g><rect class=\"l\" x=\"4\" y=\"26\" width=\"14\" height=\"22\" rx=\"4\"/></g><g><rect class=\"l\" x=\"22\" y=\"38\" width=\"24\" height=\"10\" rx=\"4\"/></g><g><rect class=\"l\" x=\"50\" y=\"30\" width=\"20\" height=\"18\" rx=\"4\"/></g></svg><g><circle class=\"c\" cx=\"27\" cy=\"47\" r=\"2\"/></g><g><circle class=\"c\" cx=\"31\" cy=\"40\" r=\"2\"/></g><g><circle class=\"c\" cx=\"38\" cy=\"37\" r=\"2\"/></g><g><circle class=\"c\" cx=\"45\" cy=\"38\" r=\"2\"/></g><g><circle class=\"o\" cx=\"52\" cy=\"37\" r=\"6\"/></g><g><path class=\"c\" d=\"M52 37c-5-6-8-9.500-8-13.500a8 8 0 0 1 16 0c0 4-3 7.500-8 13.500z\"/><circle class=\"w\" cx=\"52\" cy=\"23.500\" r=\"3\"/></g></svg>",
        css: "&{--t:3.6s}& svg svg g{--a:ot-ld-tile;--d:calc(var(--i)*.045)}&>svg>g:nth-of-type(n){--a:ot-ld-mark;--d:calc(var(--i)*.03 + .02)}&>svg>g:nth-of-type(5){--a:ot-ld-ping;--d:.5;opacity:0}&>svg>g:nth-of-type(6){--a:ot-ld-pin;--d:0;transform-origin:50% 100%}",
    },
    Scene {
        name: "file",
        html: "<svg viewBox=\"0 0 96 64\"><path class=\"p\" d=\"M33 3h21l13 13v39a6 6 0 0 1-6 6H33a6 6 0 0 1-6-6V9a6 6 0 0 1 6-6z\"/><path class=\"l\" d=\"M54 3l13 13h-9a4 4 0 0 1-4-4z\"/><g><rect class=\"c\" x=\"35\" y=\"14\" width=\"13\" height=\"4\" rx=\"2\"/></g><g><rect class=\"l\" x=\"35\" y=\"25\" width=\"24\" height=\"3.500\" rx=\"1.750\"/></g><g><rect class=\"l\" x=\"35\" y=\"33\" width=\"20\" height=\"3.500\" rx=\"1.750\"/></g><g><rect class=\"l\" x=\"35\" y=\"41\" width=\"24\" height=\"3.500\" rx=\"1.750\"/></g><g><rect class=\"l\" x=\"35\" y=\"49\" width=\"14\" height=\"3.500\" rx=\"1.750\"/></g></svg>",
        css: "&{--t:3.2s}& g{--a:ot-ld-write;transform-origin:0 50%;--d:calc(var(--i)*.075)}",
    },
    Scene {
        name: "image",
        html: "<svg viewBox=\"0 0 96 64\"><rect class=\"p\" x=\"14\" y=\"4\" width=\"68\" height=\"56\" rx=\"9\"/><svg x=\"19\" y=\"9\" width=\"58\" height=\"46\" viewBox=\"0 0 58 46\"><rect class=\"l\" width=\"58\" height=\"46\" rx=\"5\" opacity=\".55\"/><g><circle class=\"c\" cx=\"42\" cy=\"13\" r=\"6\"/></g><g><path class=\"c\" d=\"M-6 52L16 21a3 3 0 0 1 5 0L43 52z\" opacity=\".45\"/></g><g><path class=\"c\" d=\"M20 52L38 31a3 3 0 0 1 4.600 0L62 54z\"/></g></svg></svg>",
        css: "&{--t:3.6s}& g{--a:ot-ld-rise;--rise:34px}& g:nth-of-type(2){--d:.05;--rise:30px}& g:nth-of-type(3){--d:.1;--rise:26px}",
    },
    Scene {
        name: "code",
        html: "<svg viewBox=\"0 0 96 64\"><rect class=\"p\" x=\"10\" y=\"4\" width=\"76\" height=\"56\" rx=\"9\"/><circle class=\"l\" cx=\"19\" cy=\"12\" r=\"2.200\"/><circle class=\"l\" cx=\"26\" cy=\"12\" r=\"2.200\"/><circle class=\"l\" cx=\"33\" cy=\"12\" r=\"2.200\"/><g><rect class=\"c\" x=\"18\" y=\"22\" width=\"12\" height=\"3.600\" rx=\"1.800\"/><rect class=\"l\" x=\"33\" y=\"22\" width=\"24\" height=\"3.600\" rx=\"1.800\"/></g><g><rect class=\"l\" x=\"25\" y=\"30\" width=\"16\" height=\"3.600\" rx=\"1.800\"/><rect class=\"c\" x=\"44\" y=\"30\" width=\"22\" height=\"3.600\" rx=\"1.800\" opacity=\".6\"/></g><g><rect class=\"c\" x=\"25\" y=\"38\" width=\"9\" height=\"3.600\" rx=\"1.800\"/><rect class=\"l\" x=\"37\" y=\"38\" width=\"34\" height=\"3.600\" rx=\"1.800\"/></g><g><rect class=\"l\" x=\"18\" y=\"46\" width=\"20\" height=\"3.600\" rx=\"1.800\"/></g><g><rect class=\"c\" x=\"41\" y=\"44.500\" width=\"2.600\" height=\"7\" rx=\"1\"/></g></svg>",
        css: "&{--t:3.4s}& g{--a:ot-ld-write;--e:steps(14,end);transform-origin:0 50%;--d:calc(var(--i)*.1)}& g:nth-of-type(5){--a:ot-ld-blink;--k:.3;--d:0}",
    },
    Scene {
        name: "payment",
        html: "<svg viewBox=\"0 0 96 64\"><g><rect class=\"c\" x=\"12\" y=\"12\" width=\"60\" height=\"38\" rx=\"7\"/><rect class=\"w\" x=\"20\" y=\"21\" width=\"11\" height=\"8\" rx=\"2.500\" opacity=\".9\"/><rect class=\"w\" x=\"20\" y=\"38\" width=\"22\" height=\"3.400\" rx=\"1.700\" opacity=\".6\"/><rect class=\"w\" x=\"54\" y=\"38\" width=\"10\" height=\"3.400\" rx=\"1.700\" opacity=\".6\"/><svg x=\"12\" y=\"12\" width=\"60\" height=\"38\" viewBox=\"0 0 60 38\"><g><path class=\"w\" d=\"M-14 40L4-2h9L-5 40z\" opacity=\".3\"/></g></svg></g><g><path class=\"o\" d=\"M78 25a10 10 0 0 1 0 12\"/></g><g><path class=\"o\" d=\"M83 21a17 17 0 0 1 0 20\"/></g><g><path class=\"o\" d=\"M88 17a24 24 0 0 1 0 28\"/></g></svg>",
        css: "&{--t:2.4s}&>svg>g:first-child{--a:ot-ld-float}& g g{--a:ot-ld-sweep}&>svg>g:nth-child(n+2){--a:ot-ld-wave;--k:.6;--d:calc(var(--i)*.09)}",
    },
    Scene {
        name: "queue",
        html: "<svg viewBox=\"0 0 96 64\"><path class=\"o\" d=\"M8 56h80\" opacity=\".3\"/><g><circle class=\"c\" cx=\"15\" cy=\"26\" r=\"6\"/><path class=\"c\" d=\"M6 52v-7a9 9 0 0 1 18 0v7z\"/></g><g><circle class=\"c\" cx=\"37\" cy=\"26\" r=\"6\" opacity=\".6\"/><path class=\"c\" d=\"M28 52v-7a9 9 0 0 1 18 0v7z\" opacity=\".6\"/></g><g><circle class=\"c\" cx=\"59\" cy=\"26\" r=\"6\" opacity=\".4\"/><path class=\"c\" d=\"M50 52v-7a9 9 0 0 1 18 0v7z\" opacity=\".4\"/></g><g><circle class=\"c\" cx=\"81\" cy=\"26\" r=\"6\" opacity=\".24\"/><path class=\"c\" d=\"M72 52v-7a9 9 0 0 1 18 0v7z\" opacity=\".24\"/></g></svg>",
        css: "&{--t:2.6s}& g{--a:ot-ld-step;--e:cubic-bezier(.5,0,.3,1);--d:calc(var(--i)*.04)}& g:nth-of-type(1){--a:ot-ld-off}& g:nth-of-type(4){--a:ot-ld-join}",
    },
    Scene {
        name: "chart",
        html: "<svg viewBox=\"0 0 96 64\"><rect class=\"p\" x=\"10\" y=\"4\" width=\"76\" height=\"56\" rx=\"9\"/><g><rect class=\"l\" x=\"19\" y=\"36\" width=\"8.500\" height=\"16\" rx=\"2.500\"/></g><g><rect class=\"l\" x=\"31.500\" y=\"28\" width=\"8.500\" height=\"24\" rx=\"2.500\"/></g><g><rect class=\"l\" x=\"44\" y=\"33\" width=\"8.500\" height=\"19\" rx=\"2.500\"/></g><g><rect class=\"c\" x=\"56.500\" y=\"20\" width=\"8.500\" height=\"32\" rx=\"2.500\"/></g><g><rect class=\"l\" x=\"69\" y=\"26\" width=\"8.500\" height=\"26\" rx=\"2.500\"/></g><rect class=\"l\" x=\"19\" y=\"11\" width=\"20\" height=\"3.400\" rx=\"1.700\"/></svg>",
        css: "&{--t:3s}& g{--a:ot-ld-grow;--e:cubic-bezier(.3,1.3,.5,1);transform-origin:50% 100%;--d:calc(var(--i)*.05)}",
    },
    Scene {
        name: "travel",
        html: "<svg viewBox=\"0 0 96 64\"><circle class=\"c\" cx=\"12\" cy=\"52\" r=\"4\"/><circle class=\"o\" cx=\"84\" cy=\"52\" r=\"3.600\"/><path class=\"o\" d=\"M18.600 41.500A40 40 0 0 1 77.400 41.500\" opacity=\".34\" stroke-dasharray=\".1 5.600\"/><g><path class=\"c\" d=\"M59.500 27.200c1.300 0 2.400.8 2.400 1.800s-1.100 1.800-2.400 1.800h-7.200l-6 7.600h-3.600l3-7.600h-5.400l-2.200 2.800h-2.700l1.500-4.600l-1.500-4.600h2.700l2.200 2.800h5.400l-3-7.600h3.600l6 7.600z\"/></g></svg>",
        css: "&{--t:3.4s}& g{--a:ot-ld-fly;--e:cubic-bezier(.45,0,.55,1);transform-box:view-box;transform-origin:48px 69px}",
    },
    Scene {
        name: "video",
        html: "<svg viewBox=\"0 0 96 64\"><rect class=\"p\" x=\"10\" y=\"4\" width=\"76\" height=\"56\" rx=\"9\"/><g><path class=\"c\" d=\"M42.500 18.500a2 2 0 0 1 3-1.700l14 8.500a2 2 0 0 1 0 3.400l-14 8.500a2 2 0 0 1-3-1.700z\"/></g><rect class=\"l\" x=\"19\" y=\"48\" width=\"58\" height=\"3.600\" rx=\"1.800\"/><svg x=\"19\" y=\"48\" width=\"58\" height=\"3.600\" viewBox=\"0 0 58 3.600\"><g><rect class=\"c\" width=\"58\" height=\"3.600\" rx=\"1.800\"/></g></svg></svg>",
        css: "&{--t:3.6s}& g{--a:ot-ld-beat;--k:.5}& svg svg g{--a:ot-ld-buffer;--k:1}",
    },
    Scene {
        name: "list",
        html: "<svg viewBox=\"0 0 96 64\"><rect class=\"p\" x=\"14\" y=\"4\" width=\"68\" height=\"56\" rx=\"9\"/><g><rect class=\"l\" x=\"19\" y=\"9\" width=\"58\" height=\"14\" rx=\"5\"/></g><circle class=\"c\" cx=\"27\" cy=\"16\" r=\"4\" opacity=\".8\"/><rect class=\"c\" x=\"35\" y=\"14.300\" width=\"26\" height=\"3.400\" rx=\"1.700\" opacity=\".6\"/><circle class=\"c\" cx=\"27\" cy=\"32\" r=\"4\" opacity=\".8\"/><rect class=\"c\" x=\"35\" y=\"30.300\" width=\"34\" height=\"3.400\" rx=\"1.700\" opacity=\".6\"/><circle class=\"c\" cx=\"27\" cy=\"48\" r=\"4\" opacity=\".8\"/><rect class=\"c\" x=\"35\" y=\"46.300\" width=\"20\" height=\"3.400\" rx=\"1.700\" opacity=\".6\"/></svg>",
        css: "&{--t:3s}& g{--a:ot-ld-scan;--e:cubic-bezier(.6,0,.2,1)}",
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("say-a", "0%{transform:scale(.4);opacity:0}7%,90%{transform:none;opacity:1}98%,to{transform:none;opacity:0}"),
    ("say-b", "0%,20%{transform:scale(.4);opacity:0}27%,90%{transform:none;opacity:1}98%,to{transform:none;opacity:0}"),
    ("say-c", "0%,42%{transform:scale(.4);opacity:0}49%,90%{transform:none;opacity:1}98%,to{transform:none;opacity:0}"),
    ("nod", "0%,60%,to{transform:none}28%{transform:translateY(-2.2px)}"),
    ("tile", "0%{transform:scale(.6);opacity:0}12%,78%{transform:none;opacity:1}90%,to{transform:none;opacity:0}"),
    ("mark", "0%,20%{transform:scale(0)}26%,74%{transform:none;opacity:1}82%,to{opacity:0}"),
    ("ping", "0%{transform:scale(.3);opacity:.9}22%,to{transform:scale(1.5);opacity:0}"),
    ("pin", "0%,46%{transform:translateY(-16px);opacity:0;animation-timing-function:cubic-bezier(.6,0,.9,.6)}52%{transform:scale(1.12,.86);opacity:1}56%,84%{transform:none;opacity:1}94%,to{opacity:0;transform:none}"),
    ("write", "0%{transform:scaleX(0)}16%,72%{transform:none;opacity:1}84%{transform:none;opacity:0}85%,to{transform:scaleX(0);opacity:0}"),
    ("rise", "0%{transform:translateY(var(--rise))}24%,78%{transform:none}96%,to{transform:translateY(var(--rise))}"),
    ("blink", "0%,50%{opacity:1}51%,to{opacity:0}"),
    ("float", "0%,to{transform:none}50%{transform:translateY(-2px)}"),
    ("sweep", "0%,30%{transform:none}75%,to{transform:translateX(82px)}"),
    ("wave", "0%,70%,to{opacity:.18}25%{opacity:1}"),
    ("step", "0%,40%{transform:none}58%{transform:translate(-11px,-2.500px)}76%,to{transform:translateX(-22px)}"),
    ("off", "0%,30%{transform:none;opacity:1}54%,to{transform:translateX(-14px);opacity:0}"),
    ("join", "0%,46%{transform:none}64%{transform:translate(-11px,-2.500px)}80%,to{transform:translateX(-22px)}"),
    ("grow", "0%{transform:scaleY(.1)}26%,76%{transform:none}96%,to{transform:scaleY(.1)}"),
    ("fly", "0%{transform:rotate(-49deg) scale(.7);opacity:0}14%{opacity:1}50%{transform:rotate(0) scale(1)}86%{opacity:1}to{transform:rotate(49deg) scale(.7);opacity:0}"),
    ("beat", "0%,to{transform:none}50%{transform:scale(.86)}"),
    ("buffer", "0%{transform:translateX(-100%)}30%{transform:translateX(-66%)}48%{transform:translateX(-52%)}80%{transform:translateX(-10%);opacity:1}92%{transform:none;opacity:1}to{transform:none;opacity:0}"),
    ("scan", "0%,20%{transform:none}33%,53%{transform:translateY(16px)}66%,86%{transform:translateY(32px)}to{transform:none}"),
];

pub fn scene(name: &str) -> Option<&'static Scene> {
    SCENES.iter().find(|scene| scene.name == name)
}
