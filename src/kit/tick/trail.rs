use crate::kit::entry::Tell;
use crate::kit::nav::Pairs;
use crate::{Num, Strs, Visual};

mod draw;
pub mod item;
pub mod route;
pub mod words;

pub use draw::Sight;
pub use item::{crumb, CrumbItem, CrumbSet};
pub use route::{destination, walk, Stop};

props! {
    Crumbs [
        "chevron", "slash", "dot", "arrow", "caret", "pipe", "dash",
        "home", "boxed", "pills", "ribbon", "metro", "bar",
        "neon", "terminal", "aurora", "clay", "crystal",
        "wrap", "scroll", "fit", "middle", "full", "sticky", "back", "back_only",
        "link_last", "seo", "loading", "copy", "edit", "here", "keys",
    ] {
        items: CrumbSet,
        hrefs: Strs,
        path: String,
        names: Pairs,
        label: String,
        icon: Visual,
        sep: Visual,
        max: Num,
        cut: Num,
        start: N,
        end: N,
        copy: String,
        loading: bool,
        lang: String,
        onpick: Tell,
        onpath: Tell,
        link_class: String,
        current_class: String,
        sep_class: String,
        panel_class: String,
    }
}

impl<N> Crumbs<N> {
    pub fn field_words(&self) -> &'static str {
        words::word(self.lang.as_deref(), words::TrailWord::Field)
    }
}

#[macro_export]
macro_rules! crumbs {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__crumbs!(@sort $o [] [] [] [] $p $a) };
    ([$($v:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start crumbs Crumbs; items: [$($v),*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start crumbs Crumbs; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __crumbs {
    (@sort [] [$($here:tt)*] [$($copy:tt)*] [$($edit:tt)*] [$($keys:tt)*] $p:ident $a:tt) => {{
        $crate::__crumbs!(@follow [$($here)*] $p);
        let __copier: ::core::option::Option<(bool, ::std::rc::Rc<dyn Fn(&str)>)> = $crate::__crumbs!(@copier [$($copy)*]);
        let __edit: ::core::option::Option<(State<bool>, State<::std::string::String>)> = $crate::__crumbs!(@edit [$($edit)*]);
        let __keys: bool = $crate::__crumbs!(@keys [$($keys)*]);
        $crate::__crumbs!(@make $p $a __copier __edit __keys)
    }};
    (@sort [(here) $($o:tt)*] $h:tt $c:tt $e:tt $k:tt $($n:tt)*) => { $crate::__crumbs!(@sort [$($o)*] [on] $c $e $k $($n)*) };
    (@sort [copy $($o:tt)*] $h:tt $c:tt $e:tt $k:tt $($n:tt)*) => { $crate::__crumbs!(@sort [$($o)*] $h [on] $e $k $($n)*) };
    (@sort [(copy) $($o:tt)*] $h:tt $c:tt $e:tt $k:tt $($n:tt)*) => { $crate::__crumbs!(@sort [$($o)*] $h [on] $e $k $($n)*) };
    (@sort [(edit) $($o:tt)*] $h:tt $c:tt $e:tt $k:tt $($n:tt)*) => { $crate::__crumbs!(@sort [$($o)*] $h $c [on] $k $($n)*) };
    (@sort [onpath $($o:tt)*] $h:tt $c:tt $e:tt $k:tt $($n:tt)*) => { $crate::__crumbs!(@sort [$($o)*] $h $c [on] $k $($n)*) };
    (@sort [(keys) $($o:tt)*] $h:tt $c:tt $e:tt $k:tt $($n:tt)*) => { $crate::__crumbs!(@sort [$($o)*] $h $c $e [on] $($n)*) };
    (@follow [] $p:ident) => {};
    (@follow [on] $p:ident) => {
        let __at: State<::std::string::String> = state(::std::string::String::new());
        effect_with_cleanup((), move || {
            __at.set(navigate::path());
            let __watch = navigate::follow(move |_| __at.set(navigate::path()));
            move || __watch.stop()
        });
        let __path = __at.get();
        if !__path.is_empty() || $p.path.is_none() {
            $p.path = ::core::option::Option::Some(__path);
        }
    };
    (@copier []) => { ::core::option::Option::None };
    (@copier [on]) => {{
        let __copier = copier();
        ::core::option::Option::Some((__copier.copied(), ::std::rc::Rc::new(move |__text: &str| __copier.copy(__text))))
    }};
    (@edit []) => { ::core::option::Option::None };
    (@edit [on]) => { ::core::option::Option::Some((state(false), state(::std::string::String::new()))) };
    (@keys []) => { false };
    (@keys [on]) => { true };
    (@make $p:ident [$($a:tt)*] $copier:ident $edit:ident $keys:ident) => {{
        let __uid = uid();
        let __field_id = ::std::format!("crumbs-{__uid}-field");
        let __pencil = ::std::format!("crumbs-{__uid}-edit");
        let __pick = $p.onpick.clone();
        let __told = $p.onpath.take();
        let __field: ::core::option::Option<Node> = $edit.filter(|(__on, _)| __on.get()).map(|(__on, __typed)| {
            input![
                class: "ot-bc-e", id: __field_id.clone(), "type": "text", aria-label: $p.field_words(), "autocomplete": "off", "spellcheck": "false", "enterkeyhint": "go", bind: __typed,
                onblur: move |_| __on.set(false),
                onkeydown: move |__e: Event| {
                    let __text = __typed.get();
                    let __done = match (__e.key.as_str(), &__told) {
                        ("Escape", _) => true,
                        ("Enter", ::core::option::Option::Some(__tell)) if !__text.trim().is_empty() => {
                            __tell(__text.trim().to_string());
                            true
                        }
                        ("Enter", ::core::option::Option::None) => $crate::kit::trail::destination(&__text).map(|__to| navigate::to(&__to)).is_some(),
                        _ => false,
                    };
                    if __done {
                        __on.set(false);
                        let __pencil = __pencil.clone();
                        timer::after(30, move || page::focus(&__pencil));
                    }
                },
            ]
        });
        let __sight = $crate::kit::trail::Sight { uid: __uid, copied: $copier.as_ref().map(|(__copied, _)| *__copied), field: __field, edits: $edit.is_some(), keys: $keys };
        let (__trail, __stops) = $p.draw(__sight);
        let __stops = ::std::rc::Rc::new(__stops);
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::kit::badge::build(
            __trail,
            &mut |__tag, __attrs, __kids, __main| {
                let mut __made: ::std::vec::Vec<::otttter::Attr> = ::std::vec::Vec::new();
                for (__name, __value) in __attrs {
                    let mut __hear = |__event: &'static str, __run: ::std::rc::Rc<dyn Fn(::otttter::Event)>| {
                        __made.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __run(__e))) });
                    };
                    match __name {
                        "data-bc-pick" => if let ::core::option::Option::Some(__pick) = __pick.clone() {
                            __hear("click", ::std::rc::Rc::new(move |_| __pick(__value.clone())));
                        },
                        "data-bc-copy" => if let ::core::option::Option::Some((_, __copy)) = $copier.clone() {
                            __hear("click", ::std::rc::Rc::new(move |_| __copy(&__value)));
                        },
                        "data-bc-edit" => if let ::core::option::Option::Some((__on, __typed)) = $edit {
                            let __field_id = __field_id.clone();
                            __hear("click", ::std::rc::Rc::new(move |_| {
                                __typed.set(__value.clone());
                                __on.set(true);
                                let __field_id = __field_id.clone();
                                timer::after(30, move || page::focus(&__field_id));
                            }));
                        },
                        "data-bc-walk" => {
                            let (__stops, __at) = (::std::rc::Rc::clone(&__stops), __value.parse::<usize>().unwrap_or_default());
                            __hear("keydown", ::std::rc::Rc::new(move |__e: ::otttter::Event| {
                                if __e.ctrl || __e.meta || __e.alt || __e.shift {
                                    return;
                                }
                                if let ::core::option::Option::Some(__to) = $crate::kit::trail::walk(&__stops, __at, &__e.key) {
                                    page::focus(&__to);
                                }
                            }));
                        }
                        _ => __made.push(::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }),
                    }
                }
                let mut __node = Node::element(__tag, __made, __kids);
                if __main {
                    __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __own));
                }
                __node
            },
            |__svg| markup(__svg),
        )
    }};
}
