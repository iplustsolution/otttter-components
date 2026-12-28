#[macro_export]
macro_rules! megalink {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __own = $crate::__me_own!(false, [$($a)*]);
        $crate::__me_node!($p.mine(), __own)
    }};
    ($l:literal, $h:literal $(, $($t:tt)*)?) => { $crate::__go!(@start megalink Megalink; label: $l, href: $h $(, $($t)*)?) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start megalink Megalink; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start megalink Megalink; $($t)*) };
}

#[macro_export]
macro_rules! megamenu {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_mega!([$($o)*] [] [] [] [] [] $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start megamenu Megamenu; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start megamenu Megamenu; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_mega {
    ([{open $v:expr} $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] [::core::option::Option::Some($v)] $find $bar $loose $tells $($n)*) };
    ([(search) $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open [::core::option::Option::Some(state(::std::string::String::new()))] $bar $loose $tells $($n)*) };
    ([menus $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find [bar] $loose $tells $($n)*) };
    ([items $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find $bar [loose] $tells $($n)*) };
    ([sets $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find $bar [loose] $tells $($n)*) };
    ([tabs $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find $bar [loose] $tells $($n)*) };
    ([cards $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find $bar [loose] $tells $($n)*) };
    ([actions $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find $bar [loose] $tells $($n)*) };
    ([onopen $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find $bar $loose [tells] $($n)*) };
    ([$x:tt $($o:tt)*] $open:tt $find:tt $bar:tt $loose:tt $tells:tt $($n:tt)*) => { $crate::__weigh_mega!([$($o)*] $open $find $bar $loose $tells $($n)*) };
    ([] $open:tt $find:tt [bar] [loose] $tells:tt $($n:tt)*) => { ::core::compile_error!("with `menus:`, links belong to an entry: megaentry(\"Products\").items([…]), .sets([…]), .tabs([…]), .cards([…]) or .actions([…])") };
    ([] [] [] [bar] [] $tells:tt $($n:tt)*) => { $crate::__mg_bar!($($n)*) };
    ([] $open:tt $find:tt [bar] [] $tells:tt $($n:tt)*) => { ::core::compile_error!("`open:` and `search` are for one `megamenu!` without `menus:`") };
    ([] [] $find:tt [] $loose:tt [tells] $($n:tt)*) => { ::core::compile_error!("`onopen:` needs `open: state` or `menus: […]`") };
    ([] [] $find:tt [] $loose:tt [] $($n:tt)*) => { $crate::__mg_one!([::core::option::Option::None] $find $($n)*) };
    ([] $open:tt $find:tt [] $loose:tt $tells:tt $($n:tt)*) => { $crate::__mg_one!($open $find $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mg_wire {
    ($node:expr, $route:expr, { base: $base:expr, here: $here:expr, all: $all:expr, target: $target:expr, tell: $tell:expr, done: $done:expr, escape: $escape:expr, turn: $turn:expr, heard: $heard:expr $(,)? }) => {{
        type __Run = ::core::option::Option<::std::rc::Rc<dyn Fn()>>;
        struct __Wire<'a> {
            route: &'a ::std::rc::Rc<$crate::kit::mega::MegaRoute>,
            base: &'a str,
            here: &'a str,
            all: bool,
            target: ::core::option::Option<::std::string::String>,
            tell: ::core::option::Option<$crate::kit::entry::Tell>,
            done: __Run,
            escape: __Run,
            turn: ::std::rc::Rc<dyn Fn(usize)>,
            heard: &'a [(&'static str, ::otttter::EventHandler)],
            sets: usize,
            pages: usize,
        }
        fn __said(attrs: &[::otttter::Attr], name: &str) -> ::core::option::Option<::std::string::String> {
            attrs.iter().find(|__attr| __attr.name == name).and_then(|__attr| __attr.rendered()).map(|(_, __text)| __text)
        }
        fn __put(attrs: &mut ::std::vec::Vec<::otttter::Attr>, name: &'static str, text: &str) {
            attrs.push(::otttter::Attr { name, value: ::otttter::Value::Text(text.to_string()) });
        }
        fn __hear(attrs: &mut ::std::vec::Vec<::otttter::Attr>, name: &'static str, run: impl Fn(::otttter::Event) + 'static) {
            attrs.push(::otttter::Attr { name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(run)) });
        }
        fn __mine(attrs: &mut ::std::vec::Vec<::otttter::Attr>, name: &str, heard: &[(&'static str, ::otttter::EventHandler)]) -> ::core::option::Option<::otttter::EventHandler> {
            let __at = attrs.iter().position(|__attr| __attr.name == name);
            match __at.map(|__at| attrs.remove(__at).value) {
                ::core::option::Option::Some(::otttter::Value::Handler(__run)) => ::core::option::Option::Some(__run),
                _ => heard.iter().find(|(__kind, _)| *__kind == name).map(|(_, __run)| __run.clone()),
            }
        }
        fn __press(attrs: &mut ::std::vec::Vec<::otttter::Attr>, wire: &__Wire, href: ::core::option::Option<::std::string::String>, leaves: bool) {
            let __first = __mine(attrs, "click", wire.heard);
            let (__tell, __done) = (wire.tell.clone(), wire.done.clone().filter(|_| !leaves));
            __hear(attrs, "click", move |__e: ::otttter::Event| {
                let __stays = __e.ctrl || __e.meta || __e.shift;
                if let ::core::option::Option::Some(__first) = &__first {
                    __first.call(__e);
                }
                if let (::core::option::Option::Some(__tell), ::core::option::Option::Some(__href)) = (&__tell, &href) {
                    __tell(__href.clone());
                }
                if let ::core::option::Option::Some(__done) = __done.clone().filter(|_| !__stays) {
                    timer::after(0, move || __done());
                }
            });
        }
        fn __wire(node: Node, wire: &mut __Wire, at: (usize, usize)) -> Node {
            let (tag, mut attrs, children) = match node {
                Node::Element { tag, attrs, children } => (tag, attrs, children),
                Node::Fragment(__all) => return Node::Fragment(__all.into_iter().map(|__one| __wire(__one, wire, at)).collect()),
                __other => return __other,
            };
            let mut __at = at;
            match __said(&attrs, "class").unwrap_or_default().split_whitespace().next() {
                ::core::option::Option::Some("ot-mg-set") => {
                    wire.sets += 1;
                    __at.0 = wire.sets;
                }
                ::core::option::Option::Some("ot-mg-page") if !wire.all => {
                    wire.pages += 1;
                    __at.1 = wire.pages;
                }
                _ => {}
            }
            let __closes = attrs.iter().any(|__attr| __attr.name == "data-close");
            attrs.retain(|__attr| __attr.name != "data-close" && __attr.name != "data-item");
            if tag == "input" && __said(&attrs, "name") == ::core::option::Option::Some(::std::format!("{}-tab", wire.base)) {
                let __tab: usize = __said(&attrs, "value").and_then(|__text| __text.parse().ok()).unwrap_or_default();
                let __turn = ::std::rc::Rc::clone(&wire.turn);
                __hear(&mut attrs, "change", move |_| __turn(__tab));
            }
            let __href = __said(&attrs, "href").filter(|_| tag == "a");
            if let ::core::option::Option::Some(__href) = &__href {
                let __stands = $crate::kit::mega::standing(__href, wire.here);
                let __marked = __said(&attrs, "aria-current").is_some();
                if __marked || __stands != $crate::kit::mega::Standing::Apart {
                    wire.route.stands.set(true);
                }
                if !__marked && __stands == $crate::kit::mega::Standing::Page {
                    __put(&mut attrs, "aria-current", "page");
                }
                let __leaves = __said(&attrs, "target").is_some_and(|__target| __target != "_self");
                __press(&mut attrs, wire, ::core::option::Option::Some(__href.clone()), __leaves);
            } else if tag == "button" && __closes {
                if let ::core::option::Option::Some(__target) = wire.target.as_deref().filter(|_| !attrs.iter().any(|__attr| __attr.name == "popovertarget")) {
                    __put(&mut attrs, "popovertarget", __target);
                    __put(&mut attrs, "popovertargetaction", "hide");
                } else if wire.target.is_none() {
                    __press(&mut attrs, wire, ::core::option::Option::None, false);
                }
            }
            let __live = __href.is_some() || (tag == "button" && __said(&attrs, "disabled").is_none());
            if __live && __said(&attrs, "tabindex").as_deref() != ::core::option::Option::Some("-1") {
                let __id = __said(&attrs, "id").filter(|__id| !__id.is_empty()).unwrap_or_else(|| {
                    let __id = ::std::format!("{}-item-{}", wire.base, wire.route.len());
                    attrs.retain(|__attr| __attr.name != "id");
                    __put(&mut attrs, "id", &__id);
                    __id
                });
                let __spot = wire.route.add($crate::kit::mega::MegaSpot { id: __id, set: __at.0, page: __at.1 });
                let __first = __mine(&mut attrs, "keydown", wire.heard);
                let (__route, __escape) = (::std::rc::Rc::clone(wire.route), wire.escape.clone());
                __hear(&mut attrs, "keydown", move |__e: ::otttter::Event| {
                    let __free = !(__e.ctrl || __e.meta || __e.alt);
                    let __key = __e.key.clone();
                    if let ::core::option::Option::Some(__first) = &__first {
                        __first.call(__e);
                    }
                    if let ::core::option::Option::Some(__escape) = __escape.as_ref().filter(|_| __key == "Escape") {
                        __escape();
                    } else if let ::core::option::Option::Some(__to) = __route.key(__spot, &__key).filter(|_| __free) {
                        page::focus(&__to);
                    }
                });
            }
            let children = children.into_iter().map(|__one| __wire(__one, wire, __at)).collect();
            Node::Element { tag, attrs, children }
        }
        let __route: &::std::rc::Rc<$crate::kit::mega::MegaRoute> = $route;
        let mut __wires = __Wire { route: __route, base: $base, here: $here, all: $all, target: $target, tell: $tell, done: $done, escape: $escape, turn: $turn, heard: $heard, sets: 0, pages: 0 };
        __wire(Node::from($node), &mut __wires, (0, 0))
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mg_sift {
    ($node:expr, $asked:expr) => {{
        fn __text(node: &Node, out: &mut ::std::string::String) {
            match node {
                Node::Text(__text) => {
                    out.push_str(__text);
                    out.push(' ');
                }
                Node::Element { tag, children, .. } if *tag != "style" => children.iter().for_each(|__one| __text(__one, out)),
                Node::Fragment(__all) => __all.iter().for_each(|__one| __text(__one, out)),
                _ => {}
            }
        }
        fn __said(attrs: &[::otttter::Attr], name: &str) -> ::std::string::String {
            attrs.iter().find(|__attr| __attr.name == name).and_then(|__attr| __attr.rendered()).map(|(_, __text)| __text).unwrap_or_default()
        }
        fn __sift(node: Node, asked: &str, over: &str, found: &mut usize) -> Node {
            let (tag, attrs, children) = match node {
                Node::Element { tag, attrs, children } => (tag, attrs, children),
                Node::Fragment(__all) => return Node::Fragment(__all.into_iter().map(|__one| __sift(__one, asked, over, found)).collect()),
                __other => return __other,
            };
            let __class = __said(&attrs, "class");
            let mut __over = over.to_string();
            let __hide = match __class.split_whitespace().next().unwrap_or_default() {
                "ot-mg-r" | "ot-mg-c" => {
                    children.iter().for_each(|__one| __text(__one, &mut __over));
                    let __fits = $crate::kit::menu::plan::fits(&__over, asked);
                    *found += usize::from(__fits);
                    if __fits {
                        return Node::Element { tag, attrs, children };
                    }
                    true
                }
                "ot-mg-set" | "ot-mg-page" | "ot-mg-shelf" => {
                    __over.push_str(&__said(&attrs, "aria-label"));
                    __over.push(' ');
                    if !__said(&attrs, "aria-labelledby").is_empty() {
                        children.iter().take(1).for_each(|__one| __text(__one, &mut __over));
                    }
                    true
                }
                _ => false,
            };
            let __before = *found;
            let children: ::std::vec::Vec<Node> = children.into_iter().map(|__one| __sift(__one, asked, &__over, found)).collect();
            if __hide && *found == __before {
                return Node::from(::std::vec::Vec::<Node>::new());
            }
            Node::Element { tag, attrs, children }
        }
        let mut __found = 0usize;
        let __node = __sift(Node::from($node), $asked, "", &mut __found);
        (__node, __found)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mg_one {
    ([$open:expr] [$($find:expr)?] $p:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("megamenu", &__uid);
        let __mood: State<$crate::kit::mega::MegaMood> = state(::core::default::Default::default());
        let __open: ::core::option::Option<State<bool>> = $open;
        let __typed: ::core::option::Option<State<::std::string::String>> = $crate::__either!([$($find)?] ::core::option::Option::None);
        let __flat = $p.flat();
        let __open = __open.filter(|_| !__flat);
        let __shown = __open.is_some_and(|__open| __open.get());
        let __asked = __typed.map(|__typed| __typed.get()).unwrap_or_default();
        let __sifts = !__asked.trim().is_empty();
        let __now = __mood.get();
        let __fixed = $p.here.take();
        let __follows = __fixed.is_none();
        let __here = __fixed.unwrap_or_else(|| __now.here.clone());
        effect_with_cleanup(__follows, move || {
            let __visit = move || {
                let __path = navigate::path();
                if __mood.get().here != __path {
                    __mood.update(|__mood| __mood.here = __path);
                }
            };
            let __watch = __follows.then(|| {
                __visit();
                navigate::follow(move |_| __visit())
            });
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        let (__name, __tell, __opened) = ($p.label.clone(), $p.onpick.take(), $p.onopen.take());
        let __told = __name.clone().unwrap_or_default();
        effect(__shown, move || if let ::core::option::Option::Some(__opened) = __opened.filter(|_| __shown) { __opened(__told) });
        let __field = __typed.map(|_| ::std::format!("{__id}-find"));
        let __pane = $p.pane();
        let (__width, __tabs) = (__pane.width(), __pane.tabs.len());
        let __part = __pane.draw(&$p.frame(&__id, __now.tab(0), __sifts));
        let __inner = $crate::__me_node!(__part, ::std::vec::Vec::new());
        let (__inner, __found) = if __sifts { $crate::__mg_sift!(__inner, &__asked) } else { (__inner, 1) };
        let __route = ::std::rc::Rc::new($crate::kit::mega::MegaRoute { top: __field.clone(), mirrored: $p.mirrored(), shown: __now.tab(0), ..::core::default::Default::default() });
        let (__own, __heard) = $crate::__pk_split!([$($a)*], ["click", "keydown"]);
        let __back = $p.trigger.as_ref().and_then(|__own| $crate::__id_in!(::core::option::Option::Some(__own))).unwrap_or_else(|| ::std::format!("{__id}-trigger"));
        let __escape: ::core::option::Option<::std::rc::Rc<dyn Fn()>> = match __open {
            ::core::option::Option::Some(__open) => {
                let __back = __back.clone();
                ::core::option::Option::Some(::std::rc::Rc::new(move || {
                    __open.set(false);
                    page::focus(&__back);
                }))
            }
            ::core::option::Option::None => ::core::option::Option::None,
        };
        let __done: ::core::option::Option<::std::rc::Rc<dyn Fn()>> = if __flat { ::core::option::Option::None } else {
            ::core::option::Option::Some(::std::rc::Rc::new(move || {
                match __open {
                    ::core::option::Option::Some(__open) => __open.set(false),
                    ::core::option::Option::None => __mood.update(|__mood| __mood.renew()),
                }
                if let ::core::option::Option::Some(__typed) = __typed.filter(|__typed| !__typed.get().is_empty()) {
                    __typed.set(::std::string::String::new());
                }
            }))
        };
        let __inner = $crate::__mg_wire!(__inner, &__route, {
            base: &__id,
            here: &__here,
            all: __sifts,
            target: (__open.is_none() && !__flat).then(|| __id.clone()),
            tell: __tell,
            done: __done,
            escape: __escape.clone(),
            turn: ::std::rc::Rc::new(move |__tab: usize| __mood.update(|__mood| __mood.turn_to(0, __tab))),
            heard: &__heard,
        });
        let __find = __typed.map(|__typed| {
            let (__box, __class) = $p.find_classes();
            let __says = $p.placeholder.take().unwrap_or_else(|| $p.say($crate::kit::menu::words::MenuWord::Search).into());
            let (__way, __escape) = (::std::rc::Rc::clone(&__route), __escape.clone());
            div![
                class: __box, span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::search().to_string())],
                input![
                    class: __class, id: __field.clone(), "type": "search", placeholder: __says.clone(), aria-label: __says, "autocomplete": "off", "spellcheck": "false", "enterkeyhint": "go", autofocus: !__flat && __open.is_none(), bind: __typed,
                    onkeydown: move |__e: Event| match (__e.key.as_str(), &__escape) {
                        ("ArrowDown" | "Enter", _) => page::focus(&__way.first().unwrap_or_default()),
                        ("ArrowUp", _) => page::focus(&__way.last().unwrap_or_default()),
                        ("Escape", ::core::option::Option::Some(__escape)) => __escape(),
                        _ => {}
                    },
                ],
            ]
        });
        let __none = (__found == 0).then(|| p![class: "ot-mg-dim px-4 pb-8 pt-4 text-center text-stone-500 dark:text-stone-400", role: "status", $p.empty.take().unwrap_or_else(|| $p.say($crate::kit::menu::words::MenuWord::Nothing).into())]);
        let __panel = div![
            id: __id.clone(), role: "group", aria-label: __name,
            class: if __open.is_some() { $p.hang_classes(__width) } else { $p.float_classes(__width) },
            data-full: ($p.look.has("full") && !__flat).then_some(""), data-sheet: ($p.look.has("sheet") && !__flat).then_some(""), data-flat: __flat.then_some(""),
        ];
        let __mode = match (__open, __typed) {
            _ if __flat => $crate::__me_own!(false, [data-open: "true",]),
            (::core::option::Option::Some(_), _) => {
                let __escape = __escape.clone();
                $crate::__me_own!(false, [data-open: __shown.to_string(), onkeydown: move |__e: Event| if let ::core::option::Option::Some(__escape) = __escape.as_ref().filter(|_| __e.key == "Escape") { __escape() },])
            }
            (_, ::core::option::Option::Some(__typed)) => $crate::__me_own!(false, ["popover": "auto", ontoggle: move |_| if !__typed.get().is_empty() { __typed.set(::std::string::String::new()) },]),
            _ => $crate::__me_own!(false, ["popover": "auto",]),
        };
        let __panel = $crate::__pk_merge!(__panel, __mode);
        let __panel = $crate::__pk_merge!(__panel, __own);
        let __panel = $crate::__pk_merge!(__panel, __heard.into_iter().map(|(__name, __run)| ::otttter::Attr { name: __name, value: ::otttter::Value::Handler(__run) }));
        let __labels = $crate::__is_named!(&__panel);
        let __panel = if __labels { __panel } else if __flat { $crate::__fill!(__panel, [aria-label: $p.tell($crate::kit::mega::words::MegaWord::Menu),]) } else { $crate::__fill!(__panel, [aria-labelledby: __back.clone(),]) };
        let __panel = match __panel {
            Node::Element { tag, attrs, .. } => Node::Element { tag, attrs, children: ::std::vec![Node::from(tag!("style", $p.css(__tabs, false))), Node::from(__find), __inner, Node::from(__none)] },
            __other => __other,
        };
        let __trigger = (!__flat).then(|| {
            let __trigger: Node = match $p.trigger.take() {
                ::core::option::Option::Some(__own) => __own,
                ::core::option::Option::None => {
                    let __part = $p.opener(__route.stands.get());
                    $crate::__me_node!(__part, ::std::vec::Vec::new())
                }
            };
            let __class = if ::core::matches!(__trigger, Node::Text(_)) { $p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
            let __way = ::std::rc::Rc::clone(&__route);
            let __arrows = move |__e: Event| {
                let __to = match __e.key.as_str() {
                    "ArrowDown" => __way.first(),
                    "ArrowUp" => __way.last(),
                    _ => ::core::option::Option::None,
                };
                if let ::core::option::Option::Some(__to) = __to {
                    if let ::core::option::Option::Some(__open) = __open {
                        __open.set(true);
                    }
                    timer::after(30, move || page::focus(&__to));
                }
            };
            let __trigger = match __open {
                ::core::option::Option::Some(__open) => $crate::__aim!(__trigger, __class, [aria-expanded: __shown.to_string(), aria-controls: __id.clone(), onkeydown: __arrows, onclick: move |_| __open.set(!__open.get()),]),
                ::core::option::Option::None => $crate::__aim!(__trigger, __class, ["popovertarget": __id.clone(), onkeydown: __arrows,]),
            };
            $crate::__fill!(__trigger, [id: __back,])
        });
        if __open.is_some() {
            let __to = __field.unwrap_or_default();
            effect(__shown, move || if __shown && !__to.is_empty() { timer::after(20, move || page::focus(&__to)); });
        }
        span![
            class: $p.wrap_classes(),
            __shown.then(|| span![class: "fixed inset-0 z-[79]", aria-hidden: "true", onclick: move |_| if let ::core::option::Option::Some(__open) = __open { __open.set(false) }]),
            __trigger,
            ::otttter::keyed(__now.turn, __panel),
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mg_bar {
    ($p:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("megamenu", &__uid);
        let __mood: State<$crate::kit::mega::MegaMood> = state(::core::default::Default::default());
        let __travel: ::otttter::Keep<::std::rc::Rc<$crate::kit::mega::MegaTravel>> = keep(::core::default::Default::default());
        let __travel = __travel.get();
        let __now = __mood.get();
        let __fixed = $p.here.take();
        let __here = __fixed.clone().unwrap_or_else(|| __now.here.clone());
        effect_with_cleanup((), move || {
            let __path = navigate::path();
            __mood.update(|__mood| {
                __mood.live = true;
                __mood.here = __path;
            });
            let __watch = navigate::follow(move |_| {
                let __path = navigate::path();
                __mood.update(|__mood| {
                    __mood.shut();
                    __mood.here = __path;
                });
            });
            move || __watch.stop()
        });
        let __entries: ::std::vec::Vec<$crate::MegaEntry<Node>> = $p.menus.take().map(|__menus| __menus.0).unwrap_or_default();
        let (__tell, __opened, __mirrored, __hovers) = ($p.onpick.take(), $p.onopen.take(), $p.mirrored(), $p.hovers(true));
        let __told = __now.open.and_then(|__at| __entries.get(__at)).map(|__entry| __entry.label.clone());
        effect(__now.open, move || if let (::core::option::Option::Some(__opened), ::core::option::Option::Some(__told)) = (__opened, __told) { __opened(__told) });
        let (__watched, __stroke, __veto) = (__now.open.is_some(), __id.clone(), ::std::rc::Rc::clone(&__travel));
        effect_with_cleanup(__watched, move || {
            let __watch = __watched.then(|| window::watch_keys(move |__key| {
                let __now = __mood.get();
                if let ::core::option::Option::Some(__at) = __now.open.filter(|_| __key.key == "Escape") {
                    __veto.refuse(__now.open);
                    __mood.update(|__mood| __mood.shut());
                    if __now.pinned {
                        page::focus(&::std::format!("{__stroke}-t-{__at}"));
                    }
                }
            }));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        let __done: ::std::rc::Rc<dyn Fn()> = ::std::rc::Rc::new(move || {
            let __narrow = !window::matches("(min-width:48rem)");
            __mood.update(|__mood| {
                __mood.shut();
                if __narrow {
                    __mood.renew();
                }
            });
        });
        let (__own, __heard) = $crate::__pk_split!([$($a)*], ["click", "keydown"]);
        let __count = __entries.len();
        let __tabs = __entries.iter().map(|__entry| __entry.pane.tabs.len()).max().unwrap_or_default();
        let __opens: ::std::rc::Rc<::std::vec::Vec<bool>> = ::std::rc::Rc::new(__entries.iter().map(|__entry| !__entry.plain()).collect());
        let __whole = $p.look.has("full");
        let __cells: ::std::vec::Vec<Node> = __entries.into_iter().enumerate().map(|(__at, mut __entry)| {
            let __plain = __entry.plain();
            let __full = __whole || __entry.full;
            let (__base, __top) = (::std::format!("{__id}-p-{__at}"), ::std::format!("{__id}-t-{__at}"));
            let __pane = ::std::mem::take(&mut __entry.pane);
            let __width = __pane.width();
            let __route = ::std::rc::Rc::new($crate::kit::mega::MegaRoute { top: ::core::option::Option::Some(__top.clone()), mirrored: __mirrored, shown: __now.tab(__at), ..::core::default::Default::default() });
            let __panel = (!__plain).then(|| {
                let __part = __pane.draw(&$p.frame(&__base, __now.tab(__at), false));
                let __inner = $crate::__me_node!(__part, ::std::vec::Vec::new());
                let __inner = $crate::__mg_wire!(__inner, &__route, {
                    base: &__base,
                    here: &__here,
                    all: false,
                    target: ::core::option::Option::None,
                    tell: __tell.clone(),
                    done: ::core::option::Option::Some(::std::rc::Rc::clone(&__done)),
                    escape: ::core::option::Option::None,
                    turn: ::std::rc::Rc::new(move |__tab: usize| __mood.update(|__mood| __mood.turn_to(__at, __tab))),
                    heard: &__heard,
                });
                div![
                    id: __base.clone(), role: "group", aria-labelledby: __top.clone(), class: $p.cell_classes(),
                    data-w: __width.to_string(), data-full: __full.then_some(""), data-seat: (__now.seat == __at).then_some(""), data-on: (__now.open == ::core::option::Option::Some(__at)).then_some(""),
                    __inner,
                ]
            });
            let __stands = (!__plain).then(|| __route.stands.get());
            let __part = __entry.trigger(&$p, &__id, __at, &__now, &__here, __stands);
            let __trigger = $crate::__me_node!(__part, ::std::vec::Vec::new());
            let (__way, __wide, __base_id) = (::std::rc::Rc::clone(&__route), ::std::rc::Rc::clone(&__opens), __id.clone());
            let __keys = move |__e: Event| {
                if __e.ctrl || __e.meta || __e.alt {
                    return;
                }
                if __e.key == "ArrowDown" {
                    if let ::core::option::Option::Some(__to) = __way.first() {
                        __mood.update(|__mood| __mood.show(__at, true));
                        timer::after(40, move || page::focus(&__to));
                    }
                } else if let ::core::option::Option::Some(__to) = $crate::kit::mega::neighbour(__at, __count, &__e.key, __mirrored) {
                    page::focus(&::std::format!("{__base_id}-t-{__to}"));
                    if __mood.get().open.is_some() && __wide.get(__to) == ::core::option::Option::Some(&true) {
                        __mood.update(|__mood| __mood.show(__to, true));
                    }
                }
            };
            let __path = ::std::rc::Rc::clone(&__travel);
            let __points = move |__e: Event| {
                if !__hovers || __e.pointer_type == "touch" || !window::matches("(min-width:48rem)") {
                    return;
                }
                let __to = (!__plain).then_some(__at);
                if let ::core::option::Option::Some((__wait, __turn)) = __path.over(__to, __mood.get().open, __e.x, __e.y, time::now()) {
                    let __path = ::std::rc::Rc::clone(&__path);
                    timer::after(__wait, move || if __path.holds(__turn) { __mood.update(|__mood| __mood.point(__to)) });
                }
            };
            let __trigger = if __plain {
                let (__tell, __shut) = (__tell.clone(), ::std::rc::Rc::clone(&__done));
                let __href = match &__trigger {
                    Node::Element { attrs, .. } => attrs.iter().find(|__attr| __attr.name == "href").and_then(|__attr| __attr.rendered()).map(|(_, __href)| __href),
                    _ => ::core::option::Option::None,
                };
                $crate::__pk_merge!(__trigger, $crate::__me_own!(false, [onkeydown: __keys, onpointermove: __points, onclick: move |__e: Event| if let ::core::option::Option::Some(__href) = &__href {
                    if let ::core::option::Option::Some(__tell) = &__tell {
                        __tell(__href.clone());
                    }
                    if !(__e.ctrl || __e.meta || __e.shift) {
                        let __shut = ::std::rc::Rc::clone(&__shut);
                        timer::after(0, move || __shut());
                    }
                },]))
            } else {
                let __press = ::std::rc::Rc::clone(&__travel);
                $crate::__pk_merge!(__trigger, $crate::__me_own!(false, [onkeydown: __keys, onpointermove: __points, onclick: move |_| {
                    __press.pressed(time::now());
                    __mood.update(|__mood| __mood.press(__at));
                },]))
            };
            div![class: "ot-mg-e", __trigger, __panel]
        }).collect();
        let __list = ::std::format!("{__id}-list");
        let __kids = ::std::mem::take(&mut $p.kids);
        let (__crown, __burger) = ($p.crown(&__list), $p.burger(&__list));
        let __entries = div![
            id: __list, class: $p.list_classes(), "popover": "auto",
            $crate::__me_node!(__crown, ::std::vec::Vec::new()),
            __cells,
            __kids,
            i![class: $p.sheet_classes(), aria-hidden: "true"],
        ];
        let __row = div![
            class: $p.row_classes(),
            $p.brand.take().map(|__own| div![class: "ot-mg-lead", __own]),
            $crate::__me_node!(__burger, ::std::vec::Vec::new()),
            ::otttter::keyed(__now.turn, __entries),
            $p.end.take().map(|__own| div![class: "ot-mg-tail", __own]),
        ];
        let (__leave, __lose, __gain, __down, __rest) = (::std::rc::Rc::clone(&__travel), ::std::rc::Rc::clone(&__travel), ::std::rc::Rc::clone(&__travel), ::std::rc::Rc::clone(&__travel), __travel);
        let __bar = nav![
            id: __id, class: $p.bar_classes(), aria-label: $p.label.take().unwrap_or_else(|| $p.tell($crate::kit::mega::words::MegaWord::Menu).into()),
            data-live: __now.live.then_some(""), data-on: __now.open.map(|_| ""), data-pinned: __now.pinned.then_some(""), data-glide: __now.glide.then_some(""), data-back: __now.back.then_some(""),
            data-dim: $p.look.has("dim").then_some(""), data-line: $p.line(),
            onpointermove: move |_| __rest.hush(),
            onpointerdown: move |_| __down.pressed(time::now()),
            onpointerleave: move |_| {
                let (__turn, __leave) = (__leave.away(), ::std::rc::Rc::clone(&__leave));
                timer::after(280, move || if __leave.holds(__turn) && __mood.get().open.is_some() { __mood.update(|__mood| __mood.leave()) });
            },
            onfocusin: move |_| __gain.hush(),
            onfocusout: move |_| if let ::core::option::Option::Some(__turn) = __lose.lost(time::now()) {
                let __lose = ::std::rc::Rc::clone(&__lose);
                timer::after(80, move || if __lose.holds(__turn) && __mood.get().open.is_some() { __mood.update(|__mood| __mood.shut()) });
            },
            tag!("style", $p.css(__tabs, true)),
            i![class: "ot-mg-v", aria-hidden: "true", onclick: move |_| __mood.update(|__mood| __mood.shut())],
            __row,
        ];
        let __bar = $crate::__pk_merge!(__bar, __own);
        $crate::__pk_merge!(__bar, __heard.into_iter().map(|(__name, __run)| ::otttter::Attr { name: __name, value: ::otttter::Value::Handler(__run) }))
    }};
}
