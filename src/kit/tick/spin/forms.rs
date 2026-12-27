pub struct Form {
    pub name: &'static str,
    pub html: &'static str,
    pub css: &'static str,
}

const ARCS: &str = "<svg class=\"animate-[spin_calc(var(--sp-t)*2.8)_var(--sp-bend,linear)_calc(var(--sp-t)*var(--sp-h,0))_infinite_var(--sp-way,normal)_var(--sp-play,running)] motion-reduce:animate-none\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\"><circle class=\"ot-sp-rail\" cx=\"12\" cy=\"12\" r=\"10.5\"/><circle class=\"origin-center animate-[spin_var(--sp-t)_var(--sp-bend,cubic-bezier(.5,0,.5,1))_calc(var(--sp-t)*var(--sp-h,0))_infinite_var(--sp-way,normal)_var(--sp-play,running)] [stroke:rgb(from_currentColor_r_g_b)] [stroke-width:calc(var(--sp-s)*24)] [stroke-linecap:var(--sp-cap,round)] [r:calc(12px_-_var(--sp-s)*12px)] motion-reduce:animate-none\" cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\" stroke-dasharray=\"64 296\"/><circle class=\"origin-center animate-[spin_var(--sp-t)_var(--sp-bend,cubic-bezier(.5,0,.5,1))_calc(var(--sp-t)*(var(--sp-h,0)_-_.087))_infinite_var(--sp-way,normal)_var(--sp-play,running)] [stroke:rgb(from_currentColor_r_g_b)] [stroke-width:calc(var(--sp-s)*24)] [stroke-linecap:var(--sp-cap,round)] [r:calc(12px_-_var(--sp-s)*12px)] motion-reduce:animate-none motion-reduce:rotate-[62deg]\" cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\" stroke-dasharray=\"64 296\"/><circle class=\"origin-center animate-[spin_var(--sp-t)_var(--sp-bend,cubic-bezier(.5,0,.5,1))_calc(var(--sp-t)*(var(--sp-h,0)_-_.173))_infinite_var(--sp-way,normal)_var(--sp-play,running)] [stroke:rgb(from_currentColor_r_g_b)] [stroke-width:calc(var(--sp-s)*24)] [stroke-linecap:var(--sp-cap,round)] [r:calc(12px_-_var(--sp-s)*12px)] motion-reduce:animate-none motion-reduce:rotate-[124deg]\" cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\" stroke-dasharray=\"64 296\"/></svg>";
const LOOP: &str = "<svg viewBox=\"0 0 24 24\"><path class=\"ot-sp-rail\" d=\"M12 12C14.51 14.46 17.01 16.7 18.79 16.7C20.57 16.7 21.6 14.46 21.6 12C21.6 9.54 20.57 7.3 18.79 7.3C17.01 7.3 14.51 9.54 12 12C9.49 14.46 6.99 16.7 5.21 16.7C3.43 16.7 2.4 14.46 2.4 12C2.4 9.54 3.43 7.3 5.21 7.3C6.99 7.3 9.49 9.54 12 12\"/></svg><i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i>";
const GEARS: &str = "<svg viewBox=\"0 0 24 24\"><g><path d=\"M7.51 3.72L7.72 1.86L9.48 1.86L9.69 3.72L11.42 4.43L12.89 3.27L14.13 4.51L12.97 5.98L13.68 7.71L15.54 7.92L15.54 9.68L13.68 9.89L12.97 11.62L14.13 13.09L12.89 14.33L11.42 13.17L9.69 13.88L9.48 15.74L7.72 15.74L7.51 13.88L5.78 13.17L4.31 14.33L3.07 13.09L4.23 11.62L3.52 9.89L1.66 9.68L1.66 7.92L3.52 7.71L4.23 5.98L3.07 4.51L4.31 3.27L5.78 4.43zM8.6 6.5a2.3 2.3 0 1 0 0 4.6a2.3 2.3 0 1 0 0-4.6z\"/></g><g><path d=\"M17.83 13.11L18.85 11.65L20.47 12.59L19.71 14.2L20.65 15.81L22.42 15.97L22.42 17.83L20.65 17.99L19.71 19.6L20.47 21.21L18.85 22.15L17.83 20.69L15.97 20.69L14.95 22.15L13.33 21.21L14.09 19.6L13.15 17.99L11.38 17.83L11.38 15.97L13.15 15.81L14.09 14.2L13.33 12.59L14.95 11.65L15.97 13.11zM16.9 15.3a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0-3.2z\"/></g></svg>";
const GLASS: &str = "<svg viewBox=\"0 0 24 24\"><g><path class=\"ot-sp-line\" d=\"M5.6 1.8h12.800M5.6 22.200h12.800M7 1.800v4.200c0 3.200 4.200 4 4.200 6s-4.200 2.800-4.200 6v4.200M17 1.800v4.200c0 3.200-4.200 4-4.200 6s4.200 2.800 4.200 6v4.200\"/><g><path d=\"M8.500 4.100c0 2.900 2 4.600 3.500 4.600s3.500-1.700 3.500-4.600z\"/></g><g><path d=\"M8.500 19.900c0-2.900 2-4.600 3.500-4.600s3.500 1.700 3.500 4.600z\"/></g></g></svg>";
const PLANE: &str = "<svg viewBox=\"0 0 24 24\"><g><path d=\"M1.500 6h4.500\"/></g><g><path d=\"M1 17.500h5\"/></g><g><path d=\"M4 21.500h4\"/></g><g><path class=\"ot-sp-solid\" d=\"M21 3L3.800 9.600L10.200 13.200z\"/><path class=\"ot-sp-cut\" d=\"M21.300 3.600L11.300 13.900L14.700 20.600z\"/></g></svg>";
const STARS: &str = "<svg viewBox=\"0 0 24 24\"><g><path d=\"M10 3.500c.9 5.200 2.300 6.700 7.500 7.600c.6.100.6.900 0 1c-5.200.9-6.600 2.300-7.500 7.500c-.1.600-.9.600-1 0c-.9-5.200-2.300-6.600-7.500-7.500c-.6-.1-.6-.9 0-1c5.200-.9 6.600-2.400 7.500-7.600c.1-.6.9-.6 1 0z\"/></g><g><path d=\"M19.300 1.900c.4 2 .9 2.600 2.900 2.900c.5.100.5.700 0 .8c-2 .4-2.500.9-2.900 2.900c-.1.500-.7.500-.8 0c-.4-2-.9-2.500-2.900-2.900c-.5-.1-.5-.7 0-.8c2-.3 2.500-.9 2.900-2.900c.1-.5.7-.5.8 0z\"/></g><g><path d=\"M19.100 16.700c.3 1.500.7 1.900 2.200 2.200c.4.100.4.600 0 .7c-1.500.3-1.900.7-2.200 2.200c-.1.400-.6.400-.7 0c-.3-1.500-.7-1.900-2.200-2.200c-.4-.1-.4-.6 0-.7c1.500-.3 1.900-.7 2.200-2.200c.1-.4.6-.4.700 0z\"/></g></svg>";
const WAVES: &str = "<svg viewBox=\"0 0 24 24\"><g><path d=\"M12 18.600h.01\"/></g><g><path d=\"M8.500 14.800a5 5 0 0 1 7 0\"/></g><g><path d=\"M5.200 11.200a9.800 9.800 0 0 1 13.600 0\"/></g><g><path d=\"M1.900 7.600a14.600 14.600 0 0 1 20.200 0\"/></g></svg>";
const LENS: &str = "<svg viewBox=\"0 0 24 24\"><path class=\"ot-sp-rail\" d=\"M3 5.500h18M3 12h11M3 18.500h15\"/><g><g><circle class=\"ot-sp-pane\" cx=\"11\" cy=\"11\" r=\"5\"/><path d=\"M14.700 14.700l4.300 4.300\"/></g></g></svg>";
const DROP: &str = "<svg viewBox=\"0 0 24 24\"><path d=\"M3 15.500v3a2.500 2.500 0 0 0 2.500 2.500h13a2.500 2.500 0 0 0 2.500-2.500v-3\"/><g><path d=\"M12 3v12M7.200 10.500l4.800 4.800l4.800-4.800\"/></g></svg>";
const RISE: &str = "<svg viewBox=\"0 0 24 24\"><path d=\"M3 15.500v3a2.500 2.500 0 0 0 2.500 2.500h13a2.500 2.500 0 0 0 2.500-2.500v-3\"/><g><path d=\"M12 15.500V3.500M7.200 8L12 3.200L16.800 8\"/></g></svg>";
const HEART: &str = "<svg viewBox=\"0 0 24 24\"><g><path d=\"M12 20.800C6 16.600 2.300 13.300 2.300 8.900C2.300 5.900 4.600 3.800 7.300 3.800c1.900 0 3.600 1 4.700 2.700c1.100-1.700 2.800-2.700 4.700-2.700c2.700 0 5 2.100 5 5.100c0 4.400-3.700 7.700-9.700 11.900z\"/></g><g><path d=\"M12 20.800C6 16.600 2.300 13.300 2.300 8.900C2.300 5.900 4.600 3.800 7.300 3.800c1.900 0 3.600 1 4.700 2.700c1.100-1.700 2.800-2.700 4.700-2.700c2.700 0 5 2.100 5 5.100c0 4.400-3.700 7.700-9.700 11.900z\"/></g></svg>";
const BALL: &str = "<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"11\"/><path d=\"M2.300 7.500h19.400M2.300 16.500h19.400\"/><g><circle cx=\"12\" cy=\"12\" r=\"11\"/></g><g><circle cx=\"12\" cy=\"12\" r=\"11\"/></g><g><circle cx=\"12\" cy=\"12\" r=\"11\"/></g></svg>";
const TRIPLE: &str = "<svg viewBox=\"0 0 24 24\"><path class=\"ot-sp-rail\" d=\"M12 4L20.300 18.500H3.700z\"/></svg><i></i><i></i><i></i>";

pub const FORMS: &[Form] = &[
    Form {
        name: "ring",
        html: ARCS,
        css: "&{--n:1.5s}& .ot-sp-rail{stroke-width:calc(var(--sp-s)*24);r:calc(12px - var(--sp-s)*12px)}",
    },
    Form {
        name: "arc",
        html: "<svg viewBox=\"0 0 24 24\"><circle class=\"ot-sp-rail\" cx=\"12\" cy=\"12\" r=\"10.5\"/><g><circle cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\"/></g></svg>",
        css: "&{--n:.8s}& circle{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*24);stroke-linecap:var(--sp-cap,round);r:calc(12px - var(--sp-s)*12px)}& .ot-sp-rail{stroke:var(--sp-f)}& g{--a:~turn}& g circle{stroke-dasharray:96 264}",
    },
    Form {
        name: "dual",
        html: "<svg viewBox=\"0 0 24 24\"><g><circle cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\"/></g><g><circle cx=\"12\" cy=\"12\" r=\"6\" pathLength=\"360\"/></g></svg>",
        css: "&{--n:1.6s}& circle{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*24);stroke-linecap:var(--sp-cap,round);r:calc(12px - var(--sp-s)*12px);stroke-dasharray:104 76}& g{--a:~turn;--e:var(--sp-e,cubic-bezier(.45,.1,.4,.95))}& g:nth-child(2){--a:~back}& g:nth-child(2) circle{r:calc(12px - var(--sp-s)*60px);opacity:.55;stroke-dasharray:84 96}",
    },
    Form {
        name: "orbit",
        html: "<i><b><s></s><s></s></b></i><i></i>",
        css: "&{--n:1.9s}&::before{content:\"\";position:absolute;inset:.1em;border:calc(var(--sp-b)*.7) solid var(--sp-f);border-radius:50%}& i:first-child{--a:~turn}& b{--a:~turn;--k:.42;inset:.1em auto auto 50%;width:0;height:0}& s{border-radius:50%;background:currentColor;inset:-.1em}& s:last-child{inset:-.2em auto auto -.045em;width:.09em;height:.09em}& i:last-child{--a:~throb;inset:.36em;border-radius:50%;background:currentColor;opacity:.4}",
    },
    Form {
        name: "comet",
        html: "<i><s></s></i>",
        css: "&{--n:.95s}& i{--a:~turn;border-radius:50%;background:conic-gradient(var(--sp-mix,transparent 4%,currentColor 100%));mask:radial-gradient(farthest-side,#0000 calc(100% - var(--sp-b) - .5px),#000 calc(100% - var(--sp-b)))}& s{inset:0 auto auto calc(50% - var(--sp-b)/2);width:var(--sp-b);height:var(--sp-b);border-radius:50%;background:var(--sp-tip,currentColor)}",
    },
    Form {
        name: "segments",
        html: "<svg viewBox=\"0 0 24 24\"><g><circle cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\"/></g><g><circle cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\"/></g><g><circle cx=\"12\" cy=\"12\" r=\"10.5\" pathLength=\"360\"/></g></svg>",
        css: "&{--n:1.8s}& circle{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*30);stroke-linecap:var(--sp-cap,round);r:calc(12px - var(--sp-s)*15px);stroke-dasharray:62 298}& g{--a:~turn;--e:var(--sp-e,cubic-bezier(.55,.1,.35,.95))}& g:nth-child(2){--d:.045;rotate:120deg}& g:nth-child(2) circle{opacity:.62}& g:nth-child(3){--d:.09;rotate:240deg}& g:nth-child(3) circle{opacity:.32}",
    },
    Form {
        name: "petals",
        html: "<i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i>",
        css: "&{--n:.95s}& i{--a:~fade;--d:calc(var(--i)*.125 - 1);rotate:calc(var(--i)*45deg);opacity:calc(.2 + var(--i)*.114)}& s{inset:.01em auto auto calc(50% - var(--sp-b)*.56);width:calc(var(--sp-b)*1.12);height:.29em;border-radius:1em;background:currentColor}",
    },
    Form {
        name: "ripple",
        html: "<i></i><i></i><i></i>",
        css: "&{--n:2.1s}& i{--a:~spread;--e:cubic-bezier(.2,.5,.4,1);--d:calc(var(--i)*-.333);border:var(--sp-b) solid;border-radius:50%;opacity:calc(.9 - var(--i)*.34);scale:calc(.3 + var(--i)*.35)}MOVE{& i:nth-child(n){scale:1}}",
    },
    Form {
        name: "pulse",
        html: "<i></i><i></i>",
        css: "&{--n:1.5s}& i{border-radius:50%;background:currentColor}& i:first-child{--a:~halo;--e:cubic-bezier(.2,.6,.3,1);opacity:.22}& i:last-child{--a:~throb;inset:.29em}",
    },
    Form {
        name: "radar",
        html: "<i></i><i></i><i></i>",
        css: "&{--n:2.2s;border-radius:50%;background:radial-gradient(closest-side,var(--sp-f) 0 4%,transparent 4% 46%,var(--sp-f) 47% 52%,transparent 53% 92%,var(--sp-f) 94%)}& i:first-child{--a:~turn;border-radius:50%;background:conic-gradient(transparent 62%,color-mix(in srgb,currentColor 72%,transparent) 99.6%,transparent)}& i:nth-child(n+2){--a:~blip;width:.13em;height:.13em;border-radius:50%;background:currentColor;opacity:.8}& i:nth-child(2){--d:-.89;inset:.22em auto auto .68em}& i:nth-child(3){--d:-.35;inset:.62em auto auto .2em}",
    },
    Form {
        name: "dots",
        html: "<i></i><i></i><i></i>",
        css: "&{--n:1.15s}& i{--a:~hop;--e:cubic-bezier(.45,0,.4,1);--d:calc(var(--i)*.13 - 1);inset:.39em auto auto calc(var(--i)*.39em);width:.22em;height:.22em;border-radius:50%;background:currentColor}",
    },
    Form {
        name: "typing",
        html: "<i></i><i></i><i></i>",
        css: "&{--n:1.3s;width:1.62em;border-radius:.5em .5em .5em .14em;background:var(--sp-f)}& i{--a:~nod;--e:cubic-bezier(.4,0,.4,1);--d:calc(var(--i)*.15 - 1);inset:.41em auto auto calc(.36em + var(--i)*.36em);width:.18em;height:.18em;border-radius:50%;background:currentColor;opacity:calc(.9 - var(--i)*.25)}",
    },
    Form {
        name: "chase",
        html: "<i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i>",
        css: "&{--n:1.9s}& i{--a:~chase;--d:calc(var(--i)*.055);rotate:calc(var(--i)*-32deg)}& s{inset:0 auto auto 43%;width:.14em;height:.14em;border-radius:50%;background:currentColor;scale:calc(1.1 - var(--i)*.13)}MOVE{& i:nth-child(n){rotate:0deg}}",
    },
    Form {
        name: "cradle",
        html: "<i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i><i><s></s></i>",
        css: "&{--n:1.1s}&::before{content:\"\";position:absolute;inset:.08em .1em auto;height:calc(var(--sp-b)*.6);border-radius:1em;background:color-mix(in srgb,currentColor 34%,transparent)}& i{inset:.12em auto auto calc(var(--i)*.16em + .1em);width:.16em;height:.72em;transform-origin:50% 0;background:linear-gradient(var(--sp-f) 0 0) 50% 0/max(1px,calc(var(--sp-b)*.36)) 78% no-repeat}& s{inset:auto 0 0;height:.16em;border-radius:50%;background:currentColor}& i:first-child{--a:~left;rotate:14deg}& i:last-child{--a:~right}MOVE{& i:first-child{rotate:0deg}}",
    },
    Form {
        name: "grid",
        html: "<i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i>",
        css: "&{--n:1.3s}& i{--a:~sink;--e:ease-in-out;inset:calc(var(--y)*.36em + .02em) auto auto calc(var(--x)*.36em + .02em);--d:calc((var(--x) + var(--y))*.11 - 1);width:.24em;height:.24em;border-radius:28%;background:currentColor;opacity:calc(1 - (var(--x) + var(--y))*.18)}& i{--x:0;--y:0}& i:nth-child(3n+2){--x:1}& i:nth-child(3n){--x:2}& i:nth-child(n+4){--y:1}& i:nth-child(n+7){--y:2}",
    },
    Form {
        name: "swap",
        html: "<i><b></b></i><i><b></b></i>",
        css: "&{--n:1.5s}& i{--a:~sway;--sp-w:.24em;--e:cubic-bezier(.37,0,.63,1);inset:.3em;translate:0}& i b{--a:~deep;border-radius:50%;background:currentColor}& i:nth-child(1) b{--d:-.25}& i:nth-child(2){--d:-.5}& i:nth-child(2) b{--d:-.75;opacity:.45}",
    },
    Form {
        name: "bars",
        html: "<i><b></b><b></b></i><i><b></b><b></b></i><i><b></b><b></b></i><i><b></b><b></b></i>",
        css: "&{--n:1s}& i{--a:~light-up;--e:cubic-bezier(.4,0,.4,1);--sp-dim:.45;--d:calc(var(--i)*.14 - 1);inset:.235em auto .235em calc(var(--i)*.28em + .01em);width:.14em}& b{--a:~up;--e:cubic-bezier(.4,0,.4,1);--sp-w:.19em;border-radius:1em;background:currentColor}& b:last-child{--a:~down}",
    },
    Form {
        name: "wave",
        html: "<i><b></b><b></b></i><i><b></b><b></b></i><i><b></b><b></b></i><i><b></b><b></b></i><i><b></b><b></b></i>",
        css: "&{--n:1.25s}& i{--a:~light-up;--e:cubic-bezier(.4,0,.4,1);--sp-dim:.5;--d:calc(max(var(--i) - 2,2 - var(--i))*.12 - 1);inset:calc(.235em + max(var(--i) - 2,2 - var(--i))*.055em) auto calc(.235em + max(var(--i) - 2,2 - var(--i))*.055em) calc(var(--i)*.215em + .015em);width:.11em}& b{--a:~up;--e:cubic-bezier(.4,0,.4,1);--sp-w:calc(.19em - max(var(--i) - 2,2 - var(--i))*.055em);border-radius:1em;background:currentColor}& b:last-child{--a:~down}",
    },
    Form {
        name: "equalizer",
        html: "<i></i><i></i><i></i><i></i>",
        css: "&{--n:1.7s;overflow:hidden}& i{--a:~level;--e:ease-in-out;--d:calc(var(--i)*-.37);inset:.04em auto auto calc(var(--i)*.27em + .01em);width:.17em;height:1em;border-radius:.07em .07em 0 0;background:currentColor;translate:0 calc(.34em - var(--i)*.09em)}& i:nth-child(2){--k:.8}& i:nth-child(4){--k:.68}MOVE{& i:nth-child(n){translate:0}}",
    },
    Form {
        name: "cube",
        html: "<u><i><b></b><b></b><b></b><b></b></i></u>",
        css: "&{--n:1.35s;perspective:3.4em}& u,& i{transform-style:preserve-3d}& u{position:absolute;inset:.22em;transform:rotateX(-26deg)}& i{--a:~roll;--e:cubic-bezier(.65,0,.3,1);transform:rotateY(-45deg)}& b{--a:~shade;--e:cubic-bezier(.65,0,.3,1);backface-visibility:hidden;border-radius:.05em;background:currentColor;opacity:1;transform:rotateY(0) translateZ(.28em)}& b:nth-child(2){--a:~light;opacity:.55;transform:rotateY(90deg) translateZ(.28em)}& b:nth-child(3){--a:none;opacity:.55;transform:rotateY(180deg) translateZ(.28em)}& b:nth-child(4){--a:none;opacity:.3;transform:rotateX(90deg) translateZ(.28em)}",
    },
    Form {
        name: "flip",
        html: "<i></i>",
        css: "&{--n:1.7s;perspective:2.6em}& i{--a:~flip;--e:cubic-bezier(.5,0,.3,1);inset:.13em;border-radius:.17em;background:currentColor}",
    },
    Form {
        name: "fold",
        html: "<i><b></b></i><i><b></b></i><i><b></b></i><i><b></b></i>",
        css: "&{--n:2.4s;rotate:45deg;scale:.76}& i{width:50%;height:50%;transform-origin:100% 100%;rotate:calc(var(--i)*90deg);padding:.02em;perspective:2em}& b{--a:~fold;--d:calc(var(--i)*.125);transform-origin:100% 100%;inset:.02em 0 0 .02em;background:currentColor;opacity:calc(1 - var(--i)*.2)}",
    },
    Form {
        name: "square",
        html: "<i></i><i></i>",
        css: "&{--n:1.8s}&::before{content:\"\";position:absolute;inset:.13em;border:calc(var(--sp-b)*.6) solid var(--sp-f);border-radius:.05em}& i{--a:~corner;--e:ease-in-out;width:.27em;height:.27em;border-radius:.07em;background:currentColor}& i:last-child{--d:-.5;inset:auto 0 0 auto}MOVE{& i:last-child{inset:0 auto auto 0}}",
    },
    Form {
        name: "triangle",
        html: TRIPLE,
        css: "&{--n:1.8s}& i{--a:~third;--e:cubic-bezier(.6,0,.3,1);--d:calc((var(--i) - 1)*-.3333);inset:.06em auto auto .4em;width:.2em;height:.2em;border-radius:50%;background:currentColor}& i:nth-child(3){transform:translate(.345em,.605em)}& i:nth-child(4){transform:translate(-.345em,.605em)}",
    },
    Form {
        name: "pixel",
        html: "<i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i>",
        css: "&{--n:.96s}& i{--a:~fade;--e:steps(8,end);--d:calc(var(--i)*.125 - 1);width:.28em;height:.28em;background:currentColor;opacity:calc(.12 + var(--i)*.125);left:.02em;top:.02em}& i:nth-child(2),& i:nth-child(6){left:.36em}& i:nth-child(3),& i:nth-child(4),& i:nth-child(5){left:.7em}& i:nth-child(4),& i:nth-child(8){top:.36em}& i:nth-child(5),& i:nth-child(6),& i:nth-child(7){top:.7em}",
    },
    Form {
        name: "stack",
        html: "<i><s></s></i><i><s></s></i><i><s></s></i>",
        css: "&{--n:1.8s}& i{--a:~float;--e:cubic-bezier(.4,0,.4,1);--d:calc(var(--i)*.12 - 1);z-index:calc(3 - var(--i));translate:0 calc(var(--i)*.2em - .2em);opacity:calc(1 - var(--i)*.34)}& s{inset:.16em;border-radius:.1em;background:currentColor;transform:rotateX(58deg) rotateZ(45deg)}",
    },
    Form {
        name: "morph",
        html: "<u><i></i><i></i><i></i></u>",
        css: "&{--n:1.9s}& i{--a:~quarter;--d:calc(var(--i)*.075 - 1);inset:.13em;border-radius:34%;background:currentColor;background:rgb(from currentColor r g b);rotate:calc(var(--i)*30deg)}MOVE{& i:nth-child(n){rotate:0deg}}",
    },
    Form {
        name: "bloom",
        html: "<u><i></i><i></i><i></i><i></i><i></i><i></i></u>",
        css: "&{--n:5.2s}& u{--a:~breathe;--e:cubic-bezier(.45,0,.4,1)}& i{inset:.25em;border-radius:50%;background:currentColor;opacity:.34;rotate:calc(var(--i)*60deg);transform:translateY(-.24em)}",
    },
    Form {
        name: "orb",
        html: "<u><i><s></s></i><i><s></s></i><i><s></s></i></u>",
        css: "&{--n:3.6s;border-radius:50%;box-shadow:0 .06em .24em color-mix(in srgb,currentColor 38%,transparent)}& u{position:absolute;inset:0;border-radius:50%;overflow:hidden;background:color-mix(in oklab,currentColor 82%,#000)}&::after{content:\"\";position:absolute;inset:0;border-radius:50%;background:radial-gradient(circle at 32% 20%,rgb(255 255 255/.75),transparent 34%);box-shadow:inset 0 -.05em .16em rgb(255 255 255/.4),inset 0 0 0 .5px rgb(255 255 255/.3)}& i{--a:~turn;border-radius:46% 54% 50% 50%;filter:blur(.08em)}& s{border-radius:50%;inset:-.02em .28em .46em -.02em;background:var(--sp-o1,color-mix(in oklab,currentColor 35%,#fff))}& i:nth-child(2){--a:~back;--k:1.5}& i:nth-child(2) s{inset:.42em -.06em -.06em .36em;background:var(--sp-o2,color-mix(in oklab,currentColor 45%,#38bdf8))}& i:nth-child(3){--k:.76;--d:-.4}& i:nth-child(3) s{inset:.34em .44em .1em .02em;background:var(--sp-o3,color-mix(in oklab,currentColor 40%,#f472b6))}",
    },
    Form {
        name: "globe",
        html: BALL,
        css: "&{--n:2.8s}& circle,& path{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-b)*.72);vector-effect:non-scaling-stroke}& path{opacity:.34}& g{--a:~spun;--e:cubic-bezier(.364,0,.636,1);--d:calc((var(--i) - 2)*-.3333);opacity:.72;transform:scaleX(calc(.88 - (var(--i) - 2)*.4))}",
    },
    Form {
        name: "liquid",
        html: "<u><i><b></b><b></b></i></u>",
        css: "&{--n:3s}&::before{content:\"\";position:absolute;inset:0;border:calc(var(--sp-b)*.8) solid;border-radius:50%}& u{position:absolute;inset:calc(var(--sp-b)*1.4);border-radius:50%;overflow:hidden}& i{--a:~tide;--k:1.7;--e:ease-in-out;inset:.36em 0 auto}& b{--a:~turn;inset:0 auto auto -.55em;width:1.9em;height:1.9em;border-radius:41%;background:currentColor;--e:linear;--k:1}& b:first-child{--k:1.6;opacity:.4;top:-.05em}",
    },
    Form {
        name: "heart",
        html: HEART,
        css: "&{--n:1.25s}& g{fill:currentColor}& g:first-child{--a:~halo;--e:cubic-bezier(.2,.6,.3,1);--d:.16;opacity:.2}& g:last-child{--a:~beat;--e:ease-in-out;scale:.86}",
    },
    Form {
        name: "ball",
        html: "<i></i><i><b></b></i>",
        css: "&{--n:.9s}& i:first-child{--a:~shadow;inset:auto .26em .02em;height:.09em;border-radius:50%;background:currentColor;opacity:.25}& i:last-child{--a:~toss;inset:auto .33em .08em;height:.34em;transform:translateY(-.3em)}& b{--a:~squash;border-radius:50%;background:radial-gradient(circle at 34% 28%,rgb(255 255 255/.5),transparent 46%) currentColor;transform-origin:50% 100%}",
    },
    Form {
        name: "infinity",
        html: LOOP,
        css: "&{--n:1.9s;width:1.6em}& svg{inset:-.3em 0;width:1.6em;height:1.6em}& .ot-sp-rail{fill:none;stroke:var(--sp-f);stroke-width:calc(var(--sp-s)*17);stroke-linecap:round}& i{--i:0;--a:~sway;--sp-w:.64em;--e:cubic-bezier(.37,0,.63,1);--d:calc((var(--i) - 1)*.0125 - 1);inset:calc(50% - var(--sp-b)*.62) auto auto calc(50% - var(--sp-b)*.62);width:calc(var(--sp-b)*1.24);height:calc(var(--sp-b)*1.24);transform:translateX(calc(.4em + var(--i)*.024em)) translateY(calc(.31em - var(--i)*.012em))}& b{--a:~bob;--sp-w:.3133em;--k:.5;border-radius:50%;background:currentColor;background:rgb(from currentColor r g b);--d:calc((var(--i) - 1)*.025 - 1);scale:calc(1.06 - var(--i)*.045)}",
    },
    Form {
        name: "helix",
        html: "<i><b><s></s></b><b><s></s></b></i><i><b><s></s></b><b><s></s></b></i><i><b><s></s></b><b><s></s></b></i><i><b><s></s></b><b><s></s></b></i><i><b><s></s></b><b><s></s></b></i><i><b><s></s></b><b><s></s></b></i>",
        css: "&{--n:1.7s;width:1.3em}& i{inset:.42em auto auto calc(var(--i)*.228em);width:.16em;height:.16em}& b{--a:~bob;--sp-w:.38em;--e:cubic-bezier(.37,0,.63,1);--d:calc(var(--i)*.09 - 1);transform:translateY(calc((var(--i) - 2.5)*.14em))}& s{border-radius:50%;background:currentColor;--a:~deep;--d:calc(var(--i)*.09 - 1.25)}& b:last-child{--d:calc(var(--i)*.09 - 1.5);opacity:.5;transform:translateY(calc((2.5 - var(--i))*.14em))}& b:last-child s{--d:calc(var(--i)*.09 - 1.75)}",
    },
    Form {
        name: "atom",
        html: "<i><b><s></s></b></i><i><b><s></s></b></i><i><b><s></s></b></i>",
        css: "&{--n:1.5s}&::after{content:\"\";position:absolute;inset:.4em;border-radius:50%;background:currentColor}& i{inset:.32em 0;rotate:calc(var(--i)*60deg)}& i::before{content:\"\";position:absolute;inset:0;border:calc(var(--sp-b)*.55) solid;border-radius:50%;opacity:.3}& b{--a:~sway;--sp-w:.47em;--e:cubic-bezier(.37,0,.63,1);--d:calc(var(--i)*-.37);inset:.11em .43em;transform:translateX(calc(.42em - var(--i)*.42em))}& s{border-radius:50%;background:currentColor;--a:~bob;--sp-w:.155em;--d:calc(var(--i)*-.37 - .25);transform:translateY(.12em)}",
    },
    Form {
        name: "clock",
        html: "<i><s></s></i><i><s></s></i>",
        css: "&{--n:1.5s}&::before{content:\"\";position:absolute;inset:0;border:calc(var(--sp-b)*.9) solid;border-radius:50%}&::after{content:\"\";position:absolute;inset:calc(50% - var(--sp-b)*.65);border-radius:50%;background:currentColor}& i{--a:~turn;rotate:20deg}& s{inset:auto auto 50% calc(50% - var(--sp-b)*.4);width:calc(var(--sp-b)*.8);height:.31em;border-radius:1em;background:currentColor}& i:nth-child(2){--k:8;rotate:115deg}& i:nth-child(2) s{height:.21em}",
    },
    Form {
        name: "hourglass",
        html: GLASS,
        css: "&{--n:2.6s}& .ot-sp-line{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*18);stroke-linecap:round;stroke-linejoin:round}& g{fill:currentColor}& svg>g{--a:~over;--e:cubic-bezier(.6,0,.3,1)}& g g:nth-child(2){--a:~drain;--e:linear;transform-origin:50% 36%;transform:scale(.7)}& g g:nth-child(3){--a:~pile;--e:linear;transform-origin:50% 83%;transform:scaleY(.7)}",
    },
    Form {
        name: "gears",
        html: GEARS,
        css: "&{--n:4.4s}& g{--a:~turn;fill:currentColor;fill-rule:evenodd}& g:first-child{transform-origin:8.6px 8.8px}& g:last-child{--a:~back;--k:.75;opacity:.62;transform-origin:16.9px 16.9px}",
    },
    Form {
        name: "plane",
        html: PLANE,
        css: "&{--n:1.15s}& path{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*16);stroke-linecap:round}& .ot-sp-solid,& .ot-sp-cut{fill:currentColor;stroke-width:1.2;stroke-linejoin:round}& .ot-sp-cut{opacity:.58}& g{--a:~rush;--e:linear;--d:calc(var(--i)*-.37);opacity:.5}& g:nth-child(4){--a:~glide;--k:2.2;--e:ease-in-out;opacity:1}",
    },
    Form {
        name: "sparkle",
        html: STARS,
        css: "&{--n:2.1s}& g{--a:~twinkle;--e:cubic-bezier(.4,0,.3,1);fill:currentColor}& g:first-child{--a:~glimmer;transform-origin:9.500px 11.600px}& g:nth-child(2){--d:-.62;transform-origin:18.900px 5.200px;opacity:.75}& g:nth-child(3){--d:-.28;transform-origin:18.750px 19.300px;opacity:.5}",
    },
    Form {
        name: "signal",
        html: WAVES,
        css: "&{--n:1.5s}& path{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*25);stroke-linecap:round}& g:first-child path{stroke-width:calc(var(--sp-s)*36)}& g{--a:~light-up;--e:ease-in-out;--d:calc(var(--i)*.13 - 1);opacity:calc(1 - var(--i)*.25)}",
    },
    Form {
        name: "search",
        html: LENS,
        css: "&{--n:2.4s}& path,& circle{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*24);stroke-linecap:round}& .ot-sp-rail{stroke:var(--sp-f)}& .ot-sp-pane{fill:color-mix(in srgb,currentColor 14%,transparent)}& svg>g{--a:~sway;--sp-w:4.200px;--e:cubic-bezier(.37,0,.63,1)}& g g{--a:~bob;--sp-w:3.200px;--d:-.25}",
    },
    Form {
        name: "download",
        html: DROP,
        css: "&{--n:1.4s}& path{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*24);stroke-linecap:round;stroke-linejoin:round}& g{--a:~fall;--e:cubic-bezier(.5,0,.3,1)}",
    },
    Form {
        name: "upload",
        html: RISE,
        css: "&{--n:1.4s}& path{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*24);stroke-linecap:round;stroke-linejoin:round}& g{--a:~lift;--e:cubic-bezier(.5,0,.3,1)}",
    },
    Form {
        name: "ascii",
        html: "<i>|</i><i>/</i><i>–</i><i>\\</i>",
        css: "&{--n:.56s;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-weight:700}& i{--a:~quarter-on;--e:step-end;--d:calc(var(--i)*.25 - 1);display:grid;place-items:center;font-style:normal;font-size:.8em;opacity:0}& i:nth-child(2){opacity:1}",
    },
    Form {
        name: "braille",
        html: "<i></i><i></i><i></i><i></i><i></i><i></i>",
        css: "&{--n:.84s}& i{--a:~most-on;--e:step-end;--d:calc(var(--i)*.1667 - 1);left:.25em;top:.0938em;width:.1875em;height:.1875em;border-radius:50%;background:currentColor;opacity:.14}& i:nth-child(n+3){opacity:1}& i:nth-child(2),& i:nth-child(3),& i:nth-child(4){left:.5625em}& i:nth-child(3),& i:nth-child(6){top:.4063em}& i:nth-child(4),& i:nth-child(5){top:.7188em}",
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("turn", "to{transform:rotate(1turn)}"),
    ("back", "to{transform:rotate(-1turn)}"),
    ("fade", "0%{opacity:1}to{opacity:.16}"),
    ("spread", "0%{transform:scale(.12);opacity:0}14%{opacity:1}to{transform:scale(1);opacity:0}"),
    ("halo", "0%{transform:scale(.45);opacity:.5}80%,to{transform:scale(1);opacity:0}"),
    ("throb", "0%,to{transform:none}40%{transform:scale(.78)}"),
    ("blip", "0%{opacity:1;transform:scale(1.25)}60%,to{opacity:.1;transform:scale(.7)}"),
    ("hop", "0%,64%,to{transform:none;opacity:.55}30%{transform:translateY(-.32em);opacity:1}"),
    ("nod", "0%,60%,to{transform:none;opacity:.35}28%{transform:translateY(-.1em);opacity:1}"),
    ("chase", "0%{transform:none;opacity:0;animation-timing-function:cubic-bezier(.4,.2,.6,.8)}8%{opacity:1}22%{transform:rotate(150deg);animation-timing-function:cubic-bezier(.3,.3,.7,.7)}58%{transform:rotate(240deg);animation-timing-function:cubic-bezier(.4,.2,.6,.8)}86%{opacity:1}93%,to{transform:rotate(1turn);opacity:0}"),
    ("left", "0%,50%,to{transform:none;animation-timing-function:cubic-bezier(.2,.5,.4,1)}25%{transform:rotate(34deg);animation-timing-function:cubic-bezier(.6,0,.8,.5)}"),
    ("right", "0%,50%,to{transform:none;animation-timing-function:cubic-bezier(.2,.5,.4,1)}75%{transform:rotate(-34deg);animation-timing-function:cubic-bezier(.6,0,.8,.5)}"),
    ("sink", "0%,70%,to{transform:none;opacity:1}35%{transform:scale(.42);opacity:.4}"),
    ("sway", "0%,to{transform:translateX(calc(var(--sp-w)*-1))}50%{transform:translateX(var(--sp-w))}"),
    ("bob", "0%,to{transform:translateY(calc(var(--sp-w)*-1))}50%{transform:translateY(var(--sp-w))}"),
    ("deep", "0%,to{transform:scale(.62)}50%{transform:scale(1.18)}"),
    ("up", "0%,70%,to{transform:none}30%{transform:translateY(calc(var(--sp-w)*-1))}"),
    ("down", "0%,70%,to{transform:none}30%{transform:translateY(var(--sp-w))}"),
    ("level", "0%,to{transform:translateY(.7em)}12%{transform:translateY(.18em)}27%{transform:translateY(.52em)}41%{transform:translateY(.05em)}58%{transform:translateY(.6em)}72%{transform:translateY(.26em)}86%{transform:translateY(.45em)}"),
    ("roll", "0%{transform:rotateY(-45deg)}to{transform:rotateY(-135deg)}"),
    ("shade", "0%{opacity:1}to{opacity:.9}"),
    ("light", "0%{opacity:.55}to{opacity:1}"),
    ("flip", "0%{transform:none;opacity:1}25%{opacity:.6}50%{transform:rotateX(-180deg);opacity:1}75%{opacity:.6}to{transform:rotateX(-180deg) rotateY(-180deg);opacity:1}"),
    ("fold", "0%,8%{transform:rotateX(-180deg);opacity:0}24%,72%{transform:none;opacity:1}90%,to{transform:rotateY(180deg);opacity:0}"),
    ("corner", "0%,to{transform:none}25%{transform:translateX(.73em) rotate(90deg) scale(.55)}50%{transform:translate(.73em,.73em) rotate(180deg)}75%{transform:translate(0,.73em) rotate(270deg) scale(.55)}"),
    ("third", "0%,to{transform:none}33.33%{transform:translate(.345em,.605em)}66.66%{transform:translate(-.345em,.605em)}"),
    ("float", "0%,60%,to{transform:none}30%{transform:translateY(-.13em)}"),
    ("quarter", "0%{transform:none;animation-timing-function:cubic-bezier(.5,0,.2,1)}46%,50%{transform:rotate(90deg) scale(.9);animation-timing-function:cubic-bezier(.5,0,.2,1)}96%,to{transform:rotate(180deg)}"),
    ("breathe", "0%,to{transform:scale(.4) rotate(-60deg);opacity:.75}50%{transform:scale(1.02) rotate(60deg);opacity:1}"),
    ("spun", "0%{transform:scaleX(1)}to{transform:scaleX(-1)}"),
    ("tide", "0%,to{transform:translateY(.12em)}50%{transform:translateY(-.1em)}"),
    ("beat", "0%,60%,to{transform:none}16%{transform:scale(1.16)}30%{transform:scale(.98)}42%{transform:scale(1.09)}"),
    ("shadow", "0%,to{transform:scaleX(1.15);opacity:.34;animation-timing-function:cubic-bezier(.2,.6,.4,1)}50%{transform:scaleX(.5);opacity:.12;animation-timing-function:cubic-bezier(.6,0,.8,.4)}"),
    ("toss", "0%,to{transform:none;animation-timing-function:cubic-bezier(.2,.6,.4,1)}50%{transform:translateY(-.56em);animation-timing-function:cubic-bezier(.6,0,.8,.4)}"),
    ("squash", "0%,to{transform:scale(1.24,.74)}14%{transform:scale(.93,1.09)}50%{transform:none}86%{transform:scale(.93,1.09)}"),
    ("over", "0%,72%{transform:none}to{transform:rotate(180deg)}"),
    ("drain", "0%{transform:none}70%,to{transform:scale(0)}"),
    ("pile", "0%{transform:scaleY(0)}70%,to{transform:none}"),
    ("rush", "0%{transform:translateX(8px);opacity:0}30%{opacity:.75}to{transform:translateX(-7px);opacity:0}"),
    ("glide", "0%,to{transform:translate(-.4px,.7px) rotate(-3deg)}50%{transform:translate(.4px,-.7px) rotate(3deg)}"),
    ("glimmer", "0%,to{transform:scale(1)}50%{transform:scale(.78) rotate(45deg)}"),
    ("twinkle", "0%,to{transform:scale(.25);opacity:.2}50%{transform:scale(1.08);opacity:1}"),
    ("light-up", "0%,70%,to{opacity:var(--sp-dim,.18)}30%{opacity:1}"),
    ("fall", "0%{transform:translateY(-6px);opacity:0}28%,66%{transform:none;opacity:1}to{transform:translateY(5px);opacity:0}"),
    ("lift", "0%{transform:translateY(6px);opacity:0}28%,66%{transform:none;opacity:1}to{transform:translateY(-5px);opacity:0}"),
    ("quarter-on", "0%{opacity:1}25%,to{opacity:0}"),
    ("most-on", "0%{opacity:1}66.6%,to{opacity:.14}"),
    ("spin", "to{transform:rotate(1turn)}"),
    ("swing", "0%,to{transform:rotate(-16deg)}50%{transform:rotate(16deg)}"),
    ("drift", "0%,to{transform:translateY(-.07em)}50%{transform:translateY(.07em)}"),
    ("swell", "0%,to{transform:scale(1)}50%{transform:scale(.82);opacity:.6}"),
    ("tip", "0%,20%{transform:none}70%,to{transform:rotateY(180deg)}"),
    ("jump", "0%,to{transform:scale(1.1,.88);animation-timing-function:cubic-bezier(.2,.6,.4,1)}18%{transform:translateY(-.1em) scale(.96,1.06)}50%{transform:translateY(-.24em);animation-timing-function:cubic-bezier(.6,0,.8,.4)}"),
    ("rest", "to{opacity:.38}"),
];

pub const MOVES: [&str; 8] = ["spin", "beat", "float", "swing", "breathe", "flip", "bounce", "draw"];

pub fn form(name: &str) -> Option<&'static Form> {
    let name = name.trim().to_ascii_lowercase();
    let name = match name.as_str() {
        "wifi" => "signal",
        "thinking" | "ai" => "sparkle",
        "voice" => "equalizer",
        "send" => "plane",
        "snake" => "pixel",
        "newton" | "pendulum" => "cradle",
        "dna" => "helix",
        "ios" => "petals",
        "terminal" => "braille",
        other => other,
    };
    FORMS.iter().find(|form| form.name == name)
}
