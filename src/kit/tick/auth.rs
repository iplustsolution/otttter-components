use std::rc::Rc;

use super::{Act, Deeds, Engine, Mind, Part, Press, Slots};
use crate::kit::cx;
use crate::kit::entry::Tell;
use crate::kit::picks::Picks;
use crate::kit::secret::{caps_now, clock, left, Guard, Password};
use crate::{Color, Look, Num, Size, Strs, Visual};

pub mod draw;
pub mod read;
pub mod scene;

pub use read::{sender, Auth, Land, News, Next, Pulse, Secret, Send, MOVE};

props! {
    AuthCard [
        "plain", "social_first", "loading", "flow", "email_first", "username", "confirm", "remember_me", "remember_email", "invite", "invited", "inbox", "nosignup", "noforgot", "noname",
        "mascot", "morph", "vivid", "flip", "start", "split", "cover", "glass", "float", "bento", "minimal", "compact", "drawer", "autofocus", "haptic", "sound", "beam",
        "glow", "neon", "aurora", "clay", "raised", "crystal", "terminal",
    ] {
        level: Num,
        title: String,
        text: String,
        logo: Visual,
        button: String,
        social: Strs,
        links: Strs,
        divider: String,
        aside: N,
        footer: N,
        loading: bool,
        title_class: String,
        button_class: String,
        app: String,
        screen: String,
        email: String,
        with: Strs,
        two: Strs,
        sso: Picks,
        accounts: Picks,
        orgs: Picks,
        org_new: String,
        extra: Picks,
        rules: Strs,
        code_length: Num,
        resend: Num,
        tries: Num,
        wait: Num,
        dial: String,
        passed: bool,
        error: String,
        good: String,
        warn: String,
        note: String,
        wrong: Picks,
        texts: Picks,
        social_look: String,
        social_shown: Num,
        side: N,
        terms: N,
        corner: N,
        quote: String,
        quote_by: String,
        quote_role: String,
        quote_face: String,
        points: Strs,
        stats: Picks,
        photo: String,
        backdrop: String,
        status: String,
        status_tone: String,
        secured: String,
        remember: String,
        hotkey: String,
        submit: Send,
        change: Tell,
        forget: Tell,
        card_class: String,
        side_class: String,
        field_class: String,
        now: String,
        pulse: Pulse,
    }
}

pub const PAGES: [&str; 18] = ["accounts", "login", "password", "magic", "mail", "phone", "sso", "signup", "forgot", "sent", "code", "reset", "org", "app", "text", "key", "backup", "done"];
const RESEND: u32 = 30;
const CALM: u32 = 180;

impl<N> AuthCard<N> {
    pub fn busy(&self) -> bool {
        self.loading == Some(true) || self.look.has("loading")
    }

    pub fn root_class(&self) -> String {
        self.look.finish("grid w-full min-w-0 max-w-sm gap-6 text-left")
    }

    pub fn card_class(&self) -> &'static str {
        if self.look.has("plain") {
            "grid gap-6"
        } else {
            "grid gap-6 rounded-2xl border border-stone-900/10 bg-white p-6 shadow-[0_1px_2px_rgba(28,25,23,0.05),0_24px_48px_-32px_rgba(28,25,23,0.35)] sm:p-8 dark:border-white/10 dark:bg-stone-900 dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.06),0_24px_48px_-28px_#000]"
        }
    }

    pub fn title_classes(&self) -> String {
        crate::tw("text-center text-2xl font-semibold tracking-tight text-balance text-stone-950 dark:text-white", self.title_class.as_deref())
    }

    pub fn button_classes(&self) -> String {
        let look = Look { color: Some(self.look.color.unwrap_or(Color::Primary)), variant: self.look.variant, radius: self.look.radius, size: if self.look.sized { self.look.size } else { Size::Md }, ..Look::default() };
        crate::tw(&cx(&[&crate::kit::button::classes(&look, false, false), "w-full"]), self.button_class.as_deref())
    }

    pub fn social_class(&self) -> &'static str {
        "inline-flex h-10 min-w-0 cursor-pointer items-center justify-center gap-2 rounded-lg border border-stone-900/15 bg-white px-3 text-sm font-semibold text-stone-800 shadow-xs transition hover:bg-stone-50 active:scale-[0.98] motion-reduce:active:scale-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:border-white/15 dark:bg-stone-950 dark:text-stone-100 dark:hover:bg-stone-800 [&_svg]:size-[1.125rem] [&_svg]:shrink-0"
    }

    pub fn social_list_class(&self, count: usize) -> &'static str {
        if count >= 2 {
            "grid grid-cols-1 gap-3 min-[360px]:grid-cols-2"
        } else {
            "grid gap-3"
        }
    }

    pub fn page(&self, at: &str) -> String {
        let known = |name: &str| match name {
            "twostep" => Some(self.two.iter().flat_map(Strs::iter).find(|way| PAGES.contains(&way.as_str())).map_or("app", String::as_str).to_string()),
            name => PAGES.contains(&name).then(|| name.to_string()),
        };
        known(at).or_else(|| known(self.screen.as_deref()?)).unwrap_or_else(|| if self.accounts.as_ref().is_some_and(|all| !all.0.is_empty()) { "accounts" } else { "login" }.into())
    }

    fn told(&self) -> Option<String> {
        let wrong: Vec<String> = self.wrong.iter().flat_map(|all| &all.0).map(|one| format!("{} {}", one.value, one.hint.as_deref().unwrap_or_default())).collect();
        (self.error.is_some() || !wrong.is_empty()).then(|| format!("{}\n{}", self.error.as_deref().unwrap_or_default(), wrong.join("\n")))
    }

    pub fn pause(&self) -> u32 {
        self.resend.map_or(RESEND, |seconds| seconds.get().max(0.0) as u32)
    }

    pub fn news(&self, page: &str, turn: u32) -> News {
        let wait = self.wait.map_or(0, |seconds| seconds.get().max(0.0) as u32);
        News { page: page.into(), turn, busy: self.busy(), error: self.told(), wait, resend: self.pause() }
    }

    pub fn main_way(&self) -> &str {
        self.with.as_ref().and_then(|ways| ways.0.first()).map_or("password", String::as_str)
    }

    pub fn landing(&self, page: &str, land: Land) -> String {
        let id = self.look.id.as_deref().unwrap_or_default();
        let email_only = self.look.has("email_first") || self.main_way() != "password";
        let wrong = self.wrong.as_ref().filter(|_| land == Land::Error).and_then(|all| all.0.first()).map(|one| one.value.clone());
        let part = match (page, land) {
            ("login", _) if self.main_way() == "phone" => "phone",
            ("login", _) if self.main_way() == "passkey" => "go",
            ("login", Land::Error) if !email_only => "password",
            ("login" | "magic" | "mail" | "sso" | "forgot", _) => "email",
            ("signup", Land::Error) => "email",
            ("signup", _) if !self.look.has("noname") => "name",
            ("signup", _) => "email",
            ("password" | "reset", _) => "password",
            ("phone", _) => "phone",
            ("code" | "app" | "text" | "backup", _) => "code",
            ("key", _) => "go",
            _ => "title",
        };
        format!("{id}-{}", wrong.as_deref().unwrap_or(part))
    }
}

#[macro_export]
macro_rules! authcard {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_auth!($o none $p $a $b) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start authcard AuthCard; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start authcard AuthCard; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_auth {
    ([] kid $p:ident $a:tt []) => { $crate::__auth_light!($p $a) };
    ([] $kid:ident $p:ident $a:tt $b:tt) => { $crate::__auth_rich!($kid $p $a $b) };
    ([kid $($o:tt)*] $kid:ident $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] kid $($n)*) };
    ([(flow) $($o:tt)*] $kid:ident $($n:tt)*) => { $crate::__auth_rich!(none $($n)*) };
    ([title $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([level $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([text $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([logo $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([button $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([social $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([links $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([divider $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([aside $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([footer $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([loading $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([title_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([button_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([($(plain)? $(social_first)? $(loading)? $(full)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(dashed)? $(gradient)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_auth!([$($o)*] $($n)*) };
    ([$one:tt $($o:tt)*] $kid:ident $p:ident $a:tt $b:tt) => { $crate::__auth_kind!([$($o)*] $kid $p $a $b) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __auth_kind {
    ([] $($n:tt)*) => { $crate::__auth_rich!($($n)*) };
    ([kid $($o:tt)*] $kid:ident $($n:tt)*) => { $crate::__auth_kind!([$($o)*] kid $($n)*) };
    ([(flow) $($o:tt)*] $kid:ident $($n:tt)*) => { $crate::__auth_rich!(none $($n)*) };
    ([$one:tt $($o:tt)*] $($n:tt)*) => { $crate::__auth_kind!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __auth_light {
    ($p:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("auth", &__uid);
        let __title_id = ::std::format!("{__id}-title");
        let __busy = $p.busy();
        let __social = $p.social.take().unwrap_or_default();
        let __links = $p.links.take().unwrap_or_default();
        let __sc = $p.social_class();
        let __buttons: ::std::vec::Vec<Node> = __social.iter().enumerate().map(|(i, name)| {
            let __icon = $crate::kit::shop::shop_brand(name).map(markup);
            let __read = ::std::format!("Continue with {name}");
            match __links.get(i) {
                ::core::option::Option::Some(href) => a![class: __sc, href: href.to_string(), aria-label: __read, __icon, span![class: "truncate", name.clone()]],
                ::core::option::Option::None => button![class: __sc, "type": "button", aria-label: __read, __icon, span![class: "truncate", name.clone()]],
            }
        }).collect();
        let __has_social = !__buttons.is_empty();
        let __socials = __has_social.then(|| div![class: $p.social_list_class(__buttons.len()), __buttons]);
        let __line = __has_social.then(|| div![class: "flex items-center gap-3 text-xs font-medium text-stone-500 dark:text-stone-400", role: "separator",
            span![class: "h-px flex-1 bg-stone-900/10 dark:bg-white/10"],
            span![class: "shrink-0", $p.divider.take().unwrap_or_else(|| "Or continue with".to_string())],
            span![class: "h-px flex-1 bg-stone-900/10 dark:bg-white/10"],
        ]);
        let __kids = ::std::mem::take(&mut $p.kids);
        let __submit = button![class: $p.button_classes(), "type": "submit", disabled: __busy, aria-busy: __busy.then_some("true"),
            __busy.then(|| span![class: $crate::kit::button::SPINNER, aria-hidden: "true"]),
            $p.button.take().unwrap_or_else(|| "Sign in".to_string())];
        let __form = form![class: "grid gap-4", aria-labelledby: __title_id.clone(), $($a)*
            __kids,
            $p.aside.take().map(|aside| div![class: "flex flex-wrap items-center justify-between gap-3 text-sm [&_a]:font-medium [&_a]:text-orange-700 [&_a:hover]:underline dark:[&_a]:text-orange-300", aside]),
            __submit,
        ];
        let __first = $p.look.has("social_first");
        div![class: $p.root_class(), id: __id.clone(),
            div![class: "grid justify-items-center gap-3 text-center",
                $p.logo.take().map(|logo| span![class: "grid size-12 place-items-center rounded-2xl bg-orange-500/12 text-2xl text-orange-600 dark:bg-orange-400/15 dark:text-orange-300 [&_svg]:size-6", aria-hidden: "true", $crate::__vis!(logo)]),
                $crate::__titled!($p 2; class: $p.title_classes(), id: __title_id.clone(), $p.title.take().unwrap_or_else(|| "Sign in to your account".to_string())),
                $p.text.take().map(|text| p![class: "text-sm text-stone-500 dark:text-stone-400", text]),
            ],
            if __first {
                div![class: $p.card_class(), __socials, __line, __form]
            } else {
                div![class: $p.card_class(), __form, __line, __socials]
            },
            $p.footer.take().map(|footer| div![class: "text-center text-sm text-stone-500 dark:text-stone-400 [&_a]:font-semibold [&_a]:text-orange-700 [&_a:hover]:underline dark:[&_a]:text-orange-300", footer]),
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __auth_rich {
    ($kid:ident $p:ident $a:tt [$b:expr]) => { $crate::__auth_run!($kid $p $a $b) };
    ($kid:ident $p:ident $a:tt []) => { $crate::__auth_run!($kid $p $a state(::std::string::String::new())) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __auth_run {
    ($kid:ident $p:ident [$($a:tt)*] $b:expr) => {{
        let __at: State<::std::string::String> = $b;
        $p.look.id = ::core::option::Option::Some($p.look.id_with("auth", &uid()));
        if ::core::stringify!($kid) == "kid" {
            $p.look.words.push("own");
        }
        let (__attrs, __caught) = $crate::__pk_split!([$($a)*], ["submit"]);
        let __page = $p.page(&__at.get());
        let __pulse: State<$crate::kit::auth::Pulse> = state($crate::kit::auth::Pulse::new(&__page));
        let __now = __pulse.get();
        let __news = $p.news(&__page, __now.turn);
        let __spots = ($p.landing(&__page, $crate::kit::auth::Land::Page), $p.landing(&__page, $crate::kit::auth::Land::Error));
        let (__moved, __here) = ($p.change.take(), __page.clone());
        effect(__news.clone(), move || {
            let (__next, __go, __land) = __pulse.get().hear(&__news, time::now());
            __pulse.set(__next);
            if let ::core::option::Option::Some(__go) = __go {
                __at.set(__go);
            }
            match __land {
                ::core::option::Option::Some($crate::kit::auth::Land::Page) => {
                    if let ::core::option::Option::Some(__moved) = &__moved {
                        __moved(__here);
                    }
                    timer::after(0, move || page::focus(&__spots.0));
                }
                ::core::option::Option::Some($crate::kit::auth::Land::Error) => {
                    timer::after(0, move || page::focus(&__spots.1));
                }
                ::core::option::Option::None => {}
            }
        });
        let __still = __page.clone();
        effect_with_cleanup((__now.shown.clone(), __page.clone()), move || {
            let __wait = (__pulse.get().shown != __still).then(|| timer::after($crate::kit::auth::MOVE, move || __pulse.set($crate::kit::auth::Pulse { shown: __still, ..__pulse.get() })));
            move || if let ::core::option::Option::Some(__wait) = __wait {
                __wait.stop();
            }
        });
        effect_with_cleanup((__now.now.to_bits(), __now.again.to_bits(), __now.free.to_bits()), move || {
            let __beat = __pulse.get().beat().map(|__wait| timer::after(__wait, move || __pulse.set($crate::kit::auth::Pulse { now: time::now(), ..__pulse.get() })));
            move || if let ::core::option::Option::Some(__beat) = __beat {
                __beat.stop();
            }
        });
        let (__told, __pause) = ($p.submit.take(), $p.pause());
        $p.submit = ::core::option::Option::Some($crate::kit::auth::sender(move |__auth: $crate::Auth| {
            let __to = __told.as_ref().and_then(|__told| __told(__auth.clone()));
            $crate::__pk_fire!(__caught, "submit", "");
            __pulse.set(__pulse.get().sent(&__auth, __to, __pause, time::now()));
        }));
        $p.now = ::core::option::Option::Some(__page);
        $p.pulse = ::core::option::Option::Some(__now);
        $crate::__tick_run!(@with $crate::kit::auth::Kit, $crate::kit::AuthCard<Node>, $p, move || __at.get(), move |__new| __at.set(__new), __attrs)
    }};
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Email,
    Password,
    Again,
    Name,
    Phone,
    Code,
    Invite,
    Accept,
    Extra(usize),
}

impl Slot {
    pub fn name(self) -> String {
        match self {
            Slot::Email => "email".into(),
            Slot::Password => "password".into(),
            Slot::Again => "again".into(),
            Slot::Name => "name".into(),
            Slot::Phone => "phone".into(),
            Slot::Code => "code".into(),
            Slot::Invite => "invite".into(),
            Slot::Accept => "accept".into(),
            Slot::Extra(at) => format!("extra-{at}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Type(Slot),
    Keys,
    Leave(Slot),
    Left(Slot),
    Tidy(String),
    Fix(String),
    Eye,
    Submit,
    Way(String),
    Go(&'static str),
    Back,
    Account(usize),
    Forget(usize),
    Another,
    Org(usize),
    NewOrg,
    Resend,
    Remember,
    More,
    Focus,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub email: Option<String>,
    pub phone: String,
    pub name: String,
    pub invite: String,
    pub code: String,
    pub password: Secret,
    pub again: Secret,
    pub secret_on: (String, u32),
    pub extra: Vec<String>,
    pub remember: bool,
    pub accepted: bool,
    pub way: String,
    pub from: String,
    pub org: String,
    pub tried: Option<String>,
    pub left: Vec<(Slot, String)>,
    pub hushed: Option<String>,
    pub shown: bool,
    pub caps: bool,
    pub more: bool,
    pub badge: String,
    pub last: String,
    pub gone: Vec<String>,
    pub resent: bool,
    pub shakes: u32,
}

pub struct Kit {
    pub p: Rc<AuthCard<()>>,
    uid: String,
    id: String,
    now: String,
    given: Vec<&'static str>,
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        AuthCard { look: $from.look, kids: Vec::new(), aside: None, footer: None, side: None, terms: None, corner: None, $($field: $from.$field,)* }
    };
}

const WORDS: [(&str, &str); 90] = [
    ("login.title", "Sign in"),
    ("login.title.app", "Sign in to {app}"),
    ("login.text", "Good to see you again."),
    ("login.button", "Sign in"),
    ("password.title", "Enter your password"),
    ("password.text", ""),
    ("password.button", "Sign in"),
    ("magic.title", "Sign in with a link"),
    ("magic.text", "We email you a link. You do not need a password."),
    ("magic.button", "Email me a link"),
    ("mail.title", "Sign in with a code"),
    ("mail.text", "We email you a short code. You do not need a password."),
    ("mail.button", "Email me a code"),
    ("phone.title", "Sign in with your phone"),
    ("phone.text", "We text you a short code."),
    ("phone.button", "Text me a code"),
    ("sso.title", "Company sign-in"),
    ("sso.text", "Write your work email and we take you to your company's sign-in page."),
    ("sso.button", "Continue"),
    ("signup.title", "Create your account"),
    ("signup.title.app", "Create your {app} account"),
    ("signup.text", "It takes less than a minute."),
    ("signup.button", "Create account"),
    ("forgot.title", "Forgot your password?"),
    ("forgot.text", "It happens. We email you a link to choose a new one."),
    ("forgot.button", "Send the link"),
    ("sent.title", "Check your email"),
    ("sent.text", "We sent a link to {email}. It can take a minute to arrive."),
    ("code.title", "Enter the code"),
    ("code.text", "We sent it to {to}."),
    ("code.button", "Continue"),
    ("reset.title", "Choose a new password"),
    ("reset.text", "You will use it from now on."),
    ("reset.button", "Save the new password"),
    ("org.title", "Choose a workspace"),
    ("org.text", "You belong to more than one."),
    ("app.title", "Two-step check"),
    ("app.text", "Write the 6-digit code from your authenticator app."),
    ("app.button", "Continue"),
    ("text.title", "Two-step check"),
    ("text.text", "Write the code we sent to your phone."),
    ("text.button", "Continue"),
    ("key.title", "Use your security key"),
    ("key.text", "Plug it in or hold it near your device, then touch it."),
    ("key.button", "Continue with the key"),
    ("backup.title", "Use a recovery code"),
    ("backup.text", "One of the codes you saved when you turned on the two-step check."),
    ("backup.button", "Continue"),
    ("accounts.title", "Choose an account"),
    ("accounts.text", "Pick up where you left off."),
    ("done.title", "You are in"),
    ("done.text", "Taking you there now."),
    ("email", "Email"),
    ("username", "Email or username"),
    ("password", "Password"),
    ("new", "New password"),
    ("again", "Repeat the password"),
    ("name", "Full name"),
    ("phone", "Phone number"),
    ("code", "Code"),
    ("backup", "Recovery code"),
    ("invite", "Invite code"),
    ("optional", "Optional"),
    ("remember", "Keep me signed in"),
    ("forgot", "Forgot password?"),
    ("signup.ask", "New here?"),
    ("signup.go", "Create an account"),
    ("login.ask", "Have an account?"),
    ("login.go", "Sign in"),
    ("back", "Back"),
    ("change", "Change"),
    ("another", "Use another account"),
    ("resend", "Send it again"),
    ("resend.wait", "Send it again in {time}"),
    ("resent", "Sent again. Check your spam folder too."),
    ("last", "Last used"),
    ("more", "More ways to sign in"),
    ("less", "Fewer ways"),
    ("way.password", "Use a password"),
    ("way.magic", "Email me a link"),
    ("way.code", "Email me a code"),
    ("way.passkey", "Continue with a passkey"),
    ("way.phone", "Use a phone number"),
    ("way.sso", "Company sign-in"),
    ("two.app", "Use the authenticator app"),
    ("two.text", "Text me a code"),
    ("two.key", "Use a security key"),
    ("two.backup", "Use a recovery code"),
    ("locked", "Too many tries. Try again in {time}."),
    ("shut", "Sign-in is locked for now. Choose a new password to go on."),
];

impl Kit {
    pub fn new<N>(mut p: AuthCard<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let mut given = Vec::new();
        let mut panels = Vec::new();
        for (name, slot) in [("aside", p.aside.take()), ("footer", p.footer.take()), ("side", p.side.take()), ("terms", p.terms.take()), ("corner", p.corner.take())] {
            if let Some(slot) = slot {
                given.push(name);
                panels.push(slot);
            }
        }
        let mut p = bare!(p: level title text logo button social links divider loading title_class button_class app screen email with two sso accounts orgs org_new extra rules code_length
            resend tries wait dial passed error good warn note wrong texts social_look social_shown quote quote_by quote_role quote_face points stats photo backdrop status status_tone secured
            remember hotkey submit change forget card_class side_class field_class now pulse);
        p.look.color = Some(p.look.color.unwrap_or(Color::Primary));
        let now = p.now.clone().unwrap_or_else(|| p.page(""));
        let id = p.look.id_with("auth", uid);
        (Kit { uid: uid.into(), id, now, given, p: Rc::new(p) }, Slots { kids, reveal: None, panels })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn own(&self) -> bool {
        self.has("own") && self.now == "login"
    }

    fn email<'a>(&'a self, mood: &'a Mood) -> &'a str {
        mood.email.as_deref().or(self.p.email.as_deref()).unwrap_or_default()
    }

    fn secret<'a>(&self, mood: &'a Mood, again: bool) -> &'a str {
        let secret = if again { &mood.again } else { &mood.password };
        if mood.secret_on == self.visit() { &secret.0 } else { "" }
    }

    fn visit(&self) -> (String, u32) {
        (self.now.clone(), self.p.pulse.as_ref().map_or(0, |pulse| pulse.visits))
    }

    fn text_of<'a>(&'a self, mood: &'a Mood, slot: Slot) -> &'a str {
        match slot {
            Slot::Email => self.email(mood),
            Slot::Password => self.secret(mood, false),
            Slot::Again => self.secret(mood, true),
            Slot::Name => &mood.name,
            Slot::Phone => &mood.phone,
            Slot::Code => &mood.code,
            Slot::Invite => &mood.invite,
            Slot::Accept => if mood.accepted { "yes" } else { "" },
            Slot::Extra(at) => mood.extra.get(at).map_or("", String::as_str),
        }
    }

    fn pulse(&self) -> Pulse {
        self.p.pulse.clone().unwrap_or_default()
    }

    fn word(&self, mood: &Mood, key: &str) -> String {
        let ours = |key: &str| self.p.texts.iter().flat_map(|all| &all.0).find(|one| one.value == key).map(|one| one.hint.clone().unwrap_or_default());
        let usual = |key: &str| WORDS.iter().find(|(name, _)| *name == key).map(|(_, text)| text.to_string());
        let app = self.p.app.as_deref().unwrap_or_default();
        let named = if app.is_empty() { None } else { usual(&format!("{key}.app")) };
        let text = ours(key).or(named).or_else(|| usual(key)).unwrap_or_default();
        let to = if mood.way == "phone" || self.now == "text" { read::dial(self.p.dial.as_deref(), &mood.phone) } else { self.email(mood).trim().to_string() };
        let to = if to.is_empty() { "you".to_string() } else { to };
        text.replace("{app}", app).replace("{email}", if self.email(mood).is_empty() { "you" } else { self.email(mood).trim() }).replace("{to}", &to)
    }

    fn left(&self, mood: &Mood, slot: Slot) -> bool {
        mood.left.iter().any(|(known, page)| *known == slot && *page == self.now)
    }

    fn say(&self, text: &str) -> String {
        self.p.texts.iter().flat_map(|all| &all.0).find(|one| one.value == text).and_then(|one| one.hint.clone()).unwrap_or_else(|| text.into())
    }

    fn ways(&self) -> Vec<&str> {
        self.p.with.as_ref().map_or_else(|| vec!["password"], |ways| ways.iter().map(String::as_str).collect())
    }

    fn length(&self) -> usize {
        self.p.code_length.map_or(6, |length| length.get().clamp(3.0, 10.0) as usize)
    }

    fn company(&self, mood: &Mood) -> Option<(String, String)> {
        read::company(self.p.sso.as_ref(), self.email(mood)).filter(|_| matches!(self.now.as_str(), "login" | "sso"))
    }

    fn counted(&self) -> bool {
        !matches!(self.now.as_str(), "accounts" | "signup" | "forgot" | "sent" | "reset" | "org" | "done")
    }

    fn locked(&self) -> Option<u32> {
        match self.pulse().free() {
            _ if !self.counted() => None,
            0 if self.p.wait.is_none() && self.p.tries.is_some_and(|tries| tries.get() <= 0.0) => Some(0),
            0 => None,
            left => Some(left),
        }
    }

    fn guard(&self, mood: &Mood) -> Guard {
        let rules = self.p.rules.clone().unwrap_or_else(|| ["min 8: At least 8 characters", "not_common"].into());
        let personal = [self.email(mood).split('@').next().unwrap_or_default(), &mood.name].into();
        Password::<()> { rules: Some(rules), personal: Some(personal), ..Password::default() }.guard()
    }

    pub fn main(&self, mood: &Mood) -> String {
        match self.now.as_str() {
            _ if self.own() => "form",
            "login" if self.company(mood).is_some() => "sso",
            "login" if self.has("email_first") && self.p.main_way() == "password" => "email",
            "login" => self.p.main_way(),
            "password" | "signup" => "password",
            "mail" => "code",
            page => page,
        }
        .into()
    }

    pub fn slots(&self, way: &str) -> Vec<Slot> {
        let named = |slot: Slot, on: bool| on.then_some(slot);
        match self.now.as_str() {
            _ if self.own() => Vec::new(),
            "login" => match way {
                "password" => vec![Slot::Email, Slot::Password],
                "phone" => vec![Slot::Phone],
                "email" | "magic" | "code" | "sso" => vec![Slot::Email],
                _ => Vec::new(),
            },
            "magic" | "mail" | "sso" | "forgot" => vec![Slot::Email],
            "phone" => vec![Slot::Phone],
            "password" => vec![Slot::Password],
            "reset" => [Some(Slot::Password), named(Slot::Again, self.has("confirm"))].into_iter().flatten().collect(),
            "signup" => {
                let secret = self.ways().contains(&"password");
                let mut all: Vec<Slot> = [named(Slot::Name, !self.has("noname")), Some(Slot::Email)].into_iter().flatten().collect();
                all.extend((0..self.p.extra.as_ref().map_or(0, |extra| extra.0.len())).map(Slot::Extra));
                all.extend([named(Slot::Password, secret), named(Slot::Again, secret && self.has("confirm")), named(Slot::Invite, self.has("invite") || self.has("invited")), named(Slot::Accept, self.given.contains(&"terms"))].into_iter().flatten());
                all
            }
            "code" | "app" | "text" | "backup" => vec![Slot::Code],
            _ => Vec::new(),
        }
    }

    pub fn fault(&self, mood: &Mood, slot: Slot) -> Option<String> {
        let text = self.text_of(mood, slot);
        let empty = text.trim().is_empty();
        let said = match slot {
            Slot::Email if empty => Some("Write your email".into()),
            Slot::Email if self.has("username") && !text.contains('@') => None,
            Slot::Email => read::mail(text).map(str::to_string).or_else(|| (self.now == "sso" && self.p.sso.is_some() && self.company(mood).is_none()).then(|| self.say("{place} is not set up for company sign-in").replace("{place}", read::place(text)))),
            Slot::Password if text.is_empty() => Some("Write your password".into()),
            Slot::Password if matches!(self.now.as_str(), "signup" | "reset") => self.guard(mood).problem(text),
            Slot::Again if text.is_empty() => Some("Write it once more".into()),
            Slot::Again => (text != self.secret(mood, false)).then(|| "The two passwords are not the same".into()),
            Slot::Name if empty => Some("Write your name".into()),
            Slot::Phone if empty => Some("Write your phone number".into()),
            Slot::Phone => read::phone(self.p.dial.as_deref(), text).map(str::to_string),
            Slot::Code if empty => Some("Write the code".into()),
            Slot::Code if self.now != "backup" && text.chars().count() < self.length() => Some(self.say("The code has {count} digits").replace("{count}", &self.length().to_string())),
            Slot::Invite if empty && self.has("invited") => Some("Write the code from your invite".into()),
            Slot::Accept if empty => Some("Tick this to go on".into()),
            Slot::Extra(at) if empty => self.p.extra.as_ref().and_then(|all| all.0.get(at)).filter(|one| one.group.as_deref() == Some("required")).map(|_| "Fill this in".into()),
            _ => None,
        };
        said.map(|text| self.say(&text))
    }

    pub fn shows(&self, mood: &Mood, slot: Slot) -> Option<String> {
        let sent = self.p.wrong.iter().flat_map(|all| &all.0).find(|one| one.value == slot.name()).and_then(|one| one.hint.clone());
        let fresh = !self.p.busy() && (mood.hushed.is_none() || mood.hushed != self.p.told());
        let tried = mood.tried.as_deref() == Some(self.now.as_str());
        let left = self.left(mood, slot) &&!self.text_of(mood, slot).is_empty();
        let ours = if tried || left { self.fault(mood, slot) } else { None };
        ours.or_else(|| sent.filter(|_| fresh))
    }

    pub fn message(&self, mood: &Mood) -> Option<(&'static str, String)> {
        if let Some(wait) = self.locked() {
            return Some(("lock", if wait == 0 { self.word(mood, "shut") } else { self.word(mood, "locked").replace("{time}", &clock(wait)) }));
        }
        if self.p.busy() {
            return None;
        }
        let tries = self.p.tries.filter(|_| self.counted()).map(|tries| self.say(&left(tries.get().max(0.0) as u32)));
        if let Some(error) = self.p.error.as_ref().filter(|_| mood.hushed.is_none() || mood.hushed != self.p.told()) {
            return Some(("bad", tries.map_or_else(|| error.clone(), |tries| format!("{}. {tries}.", error.trim_end_matches('.')))));
        }
        let resent = mood.resent.then(|| self.word(mood, "resent"));
        [("good", self.p.good.clone().or(resent)), ("warn", self.p.warn.clone().or(tries)), ("note", self.p.note.clone())].into_iter().find_map(|(tone, text)| Some((tone, text?)))
    }

    fn parent(&self, mood: &Mood) -> Option<&'static str> {
        let start = if self.p.accounts.as_ref().is_some_and(|all| all.0.len() > mood.gone.len()) { "accounts" } else { "login" };
        let from = PAGES.into_iter().find(|page| *page == mood.from && *page != self.now);
        match self.now.as_str() {
            "accounts" | "done" | "org" => None,
            "login" | "signup" => (start == "accounts").then_some(start),
            "password" => Some(if mood.from == "login" { "login" } else { start }),
            "sent" | "code" => Some(from.unwrap_or("login")),
            _ => Some("login"),
        }
    }

    fn go(&self, mind: &mut Mind, page: &str, deeds: &mut Deeds<String>) {
        let mood = &mut mind.auth;
        mood.tried = None;
        mood.left.clear();
        mood.code.clear();
        mood.resent = false;
        mood.shown = false;
        mood.hushed = self.p.told();
        deeds.value = Some(page.into());
    }

    fn send(&self, mind: &mut Mind, way: &str, deeds: &mut Deeds<String>) {
        let mood = &mut mind.auth;
        mood.hushed = None;
        mood.resent = way == "resend";
        if way != "resend" {
            mood.from.clone_from(&self.now);
            mood.way = way.into();
        }
        let own = self.p.social.iter().flat_map(Strs::iter).any(|name| name.to_lowercase() == way);
        if own || (self.now != "signup" && self.ways().contains(&way)) {
            mood.last = way.into();
        }
        let company = self.company(mood).filter(|_| way == "sso").map(|(place, _)| place);
        let auth = Auth {
            screen: self.now.clone(),
            way: way.into(),
            email: self.email(mood).trim().into(),
            phone: read::dial(self.p.dial.as_deref(), &mood.phone),
            name: mood.name.trim().into(),
            password: self.secret(mood, false).into(),
            code: mood.code.trim().into(),
            remember: mood.remember,
            accepted: mood.accepted,
            org: company.unwrap_or_else(|| mood.org.clone()),
            invite: mood.invite.trim().into(),
            extra: self.p.extra.iter().flat_map(|all| &all.0).enumerate().map(|(at, one)| (one.text.clone(), self.text_of(mood, Slot::Extra(at)).trim().to_string())).collect(),
        };
        deeds.tone = Some(660.0);
        if let Some(send) = self.p.submit.clone() {
            deeds.calls.push(Box::new(move || {
                send(auth);
            }));
        }
    }

    fn submit(&self, mind: &mut Mind, way: &str, deeds: &mut Deeds<String>) {
        let slots = if way == self.main(&mind.auth) { self.slots(way) } else { Vec::new() };
        let wrong = slots.into_iter().find_map(|slot| Some((slot, self.fault(&mind.auth, slot)?)));
        match wrong {
            None => {
                mind.auth.tried = None;
                self.send(mind, way, deeds);
            }
            Some((slot, why)) => {
                mind.auth.tried = Some(self.now.clone());
                mind.auth.shakes = mind.auth.shakes.wrapping_add(1);
                mind.said = why;
                deeds.focus = Some(format!("{}-{}", self.id, slot.name()));
                deeds.tone = Some(220.0);
            }
        }
    }

    fn enter(&self, mind: &mut Mind, slot: Slot, press: &Press, deeds: &mut Deeds<String>) {
        let mood = &mut mind.auth;
        let text = &press.value;
        if matches!(slot, Slot::Password | Slot::Again) && mood.secret_on != self.visit() {
            mood.secret_on = self.visit();
            mood.password = Secret::default();
            mood.again = Secret::default();
        }
        if slot != Slot::Accept && self.text_of(mood, slot) == text {
            return;
        }
        match slot {
            Slot::Email => mood.email = Some(text.clone()),
            Slot::Password => mood.password = Secret(text.clone()),
            Slot::Again => mood.again = Secret(text.clone()),
            Slot::Name => mood.name.clone_from(text),
            Slot::Phone => mood.phone.clone_from(text),
            Slot::Invite => mood.invite.clone_from(text),
            Slot::Accept => mood.accepted = press.checked,
            Slot::Extra(at) => {
                mood.extra.resize(mood.extra.len().max(at + 1), String::new());
                mood.extra[at].clone_from(text);
            }
            Slot::Code if self.now == "backup" => mood.code.clone_from(text),
            Slot::Code => {
                let clean = read::code(&mood.code, text, self.length());
                let full = clean.len() == self.length() && clean != mood.code;
                mood.code.clone_from(&clean);
                mood.hushed = self.p.told();
                if full && self.locked().is_none() {
                    self.submit(mind, &self.now.clone(), deeds);
                }
                if clean != *text {
                    mind.auth.code.clone_from(text);
                    deeds.later.push((0, Act::Auth(Deed::Tidy(clean))));
                }
                return;
            }
        }
        mood.hushed = self.p.told();
        mood.resent = false;
    }

    fn turn(&self, mind: &mut Mind, way: &str, deeds: &mut Deeds<String>) {
        let mailed = !self.email(&mind.auth).trim().is_empty() && read::mail(self.email(&mind.auth)).is_none();
        match way {
            "password" => self.go(mind, if self.now == "accounts" { "accounts" } else { "login" }, deeds),
            "magic" | "code" if mailed && self.now != "accounts" => self.send(mind, way, deeds),
            "magic" => self.go(mind, "magic", deeds),
            "code" => self.go(mind, "mail", deeds),
            "phone" => self.go(mind, "phone", deeds),
            "sso" => self.go(mind, "sso", deeds),
            way => self.send(mind, way, deeds),
        }
    }

    fn accounts(&self, mood: &Mood) -> Vec<(usize, &crate::kit::form::Choice)> {
        self.p.accounts.iter().flat_map(|all| &all.0).enumerate().filter(|(_, one)| !mood.gone.contains(&one.value)).collect()
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, _: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Auth(deed) = act else {
            return deeds;
        };
        mind.live = true;
        let shut = self.p.busy() || self.p.passed == Some(true);
        let held = self.locked().is_some();
        match deed {
            Deed::Type(slot) => if !(shut && matches!(slot, Slot::Code)) {
                self.enter(mind, *slot, press, &mut deeds);
            },
            Deed::Tidy(text) => mind.auth.code.clone_from(text),
            Deed::Keys => mind.auth.caps = caps_now(mind.auth.caps, &press.key, press.shift),
            Deed::Leave(slot) => {
                if matches!(slot, Slot::Password | Slot::Again) {
                    mind.auth.caps = false;
                }
                if !self.left(&mind.auth, *slot) && !matches!(slot, Slot::Code) && !(*slot == Slot::Password && !matches!(self.now.as_str(), "signup" | "reset")) {
                    deeds.later.push((CALM, Act::Auth(Deed::Left(*slot))));
                }
            }
            Deed::Left(slot) => mind.auth.left.push((*slot, self.now.clone())),
            Deed::Fix(email) => {
                mind.auth.email = Some(email.clone());
                deeds.focus = Some(format!("{}-{}", self.id, if self.slots(&self.main(&mind.auth)).contains(&Slot::Password) { "password" } else { "email" }));
            }
            Deed::Eye => mind.auth.shown = !mind.auth.shown,
            Deed::Focus => deeds.focus = Some(self.p.landing(&self.now, Land::Page)),
            Deed::More => mind.auth.more = !mind.auth.more,
            Deed::Remember => mind.auth.remember = press.checked,
            _ if shut => {}
            Deed::Go(page) => self.go(mind, page, &mut deeds),
            Deed::Back => if let Some(page) = self.parent(&mind.auth) {
                self.go(mind, page, &mut deeds);
            },
            Deed::Another => {
                mind.auth.email = Some(String::new());
                self.go(mind, "login", &mut deeds);
            }
            Deed::Forget(at) => if let Some(one) = self.p.accounts.as_ref().and_then(|all| all.0.get(*at)) {
                mind.auth.gone.push(one.value.clone());
                mind.said = self.say("{email} is removed from this list").replace("{email}", &one.value);
                if let Some(tell) = self.p.forget.clone() {
                    let email = one.value.clone();
                    deeds.calls.push(Box::new(move || tell(email)));
                }
                match self.accounts(&mind.auth).first() {
                    None => self.act_on(mind, &Deed::Another, &mut deeds),
                    Some(_) => deeds.focus = Some(format!("{}-title", self.id)),
                }
            },
            _ if held => {
                mind.auth.shakes = mind.auth.shakes.wrapping_add(1);
                deeds.tone = Some(220.0);
            }
            deed => self.act_on(mind, deed, &mut deeds),
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, _: &String, slots: Slots<N>) -> Part<N> {
        self.paint(mind, slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Auth(Deed::Focus))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, _: &String) -> String {
        let email = if self.has("remember_email") && !mind.auth.from.is_empty() { self.email(&mind.auth).trim() } else { "" };
        if mind.auth.last.is_empty() && email.is_empty() { String::new() } else { format!("{}\n{email}", mind.auth.last) }
    }

    fn load(&self, mind: &mut Mind, text: &str) -> String {
        let (way, email) = text.split_once('\n').unwrap_or((text, ""));
        mind.auth.badge = way.into();
        mind.auth.last = way.into();
        if self.has("remember_email") && !email.is_empty() && self.email(&mind.auth).is_empty() {
            mind.auth.email = Some(email.into());
            mind.auth.from = "login".into();
        }
        self.now.clone()
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

impl Kit {
    fn act_on(&self, mind: &mut Mind, deed: &Deed, deeds: &mut Deeds<String>) {
        match deed {
            Deed::Submit => {
                let way = self.main(&mind.auth);
                self.submit(mind, &way, deeds);
            }
            Deed::Way(way) => self.turn(mind, way, deeds),
            Deed::Another => {
                mind.auth.email = Some(String::new());
                self.go(mind, "login", deeds);
            }
            Deed::Account(at) => if let Some(one) = self.p.accounts.as_ref().and_then(|all| all.0.get(*at)) {
                mind.auth.email = Some(one.value.clone());
                mind.auth.from = "accounts".into();
                self.go(mind, "password", deeds);
            },
            Deed::Org(at) => if let Some(one) = self.p.orgs.as_ref().and_then(|all| all.0.get(*at)) {
                mind.auth.org.clone_from(&one.value);
                self.send(mind, "org", deeds);
            },
            Deed::NewOrg => {
                mind.auth.org.clear();
                self.send(mind, "new", deeds);
            }
            Deed::Resend if self.pulse().again() == 0 => {
                self.send(mind, "resend", deeds);
                mind.said = self.word(&mind.auth, "resent");
            }
            _ => {}
        }
    }
}
