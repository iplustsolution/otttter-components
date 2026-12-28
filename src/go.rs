#[doc(hidden)]
#[macro_export]
macro_rules! __go {
    (@start $cb:ident $P:ident; $($t:tt)*) => {{
        #[allow(unused_mut)]
        let mut __props: $crate::kit::$P<Node> = ::core::default::Default::default();
        $crate::__go!(@go $cb $P __props [] [] []; $($t)*)
    }};
    (@go $cb:ident $P:ident $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*];) => {
        $crate::$cb!(@view $p [$($a)*] [$($b)*] [$($o)*])
    };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; , $($r:tt)*) => {
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; bind : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@go $cb $P $p $a [$v] $o; $($($r)*)?)
    };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Modal $p $a [$v] $o; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; steps : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o steps $crate::kit::modal::ModalSteps(::std::vec![$(<$crate::ModalStep<Node> as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; steps : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o steps $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; at : $v:expr $(, $($r:tt)*)?) => {{
        let __at = $v;
        $crate::__go!(@keep $cb Modal $p $a $b $o at (::core::option::Option::Some($crate::kit::modal::placed(__at.get(), move |__new| __at.set(__new)))); $($($r)*)?)
    }};
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; guard : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o guard $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; busy : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o busy $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; done :$v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o done $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; expires : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o expires $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; yes_keys : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o yes_keys $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; hotkey : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Modal $p $a $b $o hotkey $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Modal $p $a $b $o onopen (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onconfirm : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Modal $p $a $b $o onconfirm (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onexpire : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Modal $p $a $b $o onexpire (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onother : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Modal $p $a $b $o onother $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onback : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Modal $p $a $b $o onback $v; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onclose : move || $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Modal $p $a $b $o onclose (::core::option::Option::Some($crate::kit::sect::bell(move |_: $crate::ModalEnd| $v))); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onclose : || $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Modal $p $a $b $o onclose (::core::option::Option::Some($crate::kit::sect::bell(|_: $crate::ModalEnd| $v))); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Modal $p $a $b $o onclose (::core::option::Option::Some($crate::kit::modal::ended($v))); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; onstep : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Modal $p $a $b $o onstep (::core::option::Option::Some($crate::kit::modal::stepped($v))); $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => {{
        $p.error = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Modal $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; swipe $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Modal $p $a $b $o swipe; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; drag $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Modal $p $a $b $o drag; $($($r)*)?) };
    (@go $cb:ident Modal $p:ident $a:tt $b:tt $o:tt; read $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Modal $p $a $b $o read; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt [$($o:tt)*]; collapsed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Sidebar $p $a $b [$($o)* {collapsed $v}]; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o items $crate::kit::side::SideRows(::std::vec![$(<$crate::SideItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; last : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o last $crate::kit::side::SideRows(::std::vec![$(<$crate::SideItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; spaces : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o spaces $crate::kit::side::SideRows(::std::vec![$(<$crate::SideItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; user_menu : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o user_menu $crate::kit::side::SideRows(::std::vec![$(<$crate::SideItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Sidebar $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; onspace : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Sidebar $p $a $b $o onspace (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; onaction : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Sidebar $p $a $b $o onaction (::core::option::Option::Some($crate::kit::side::acted($v))); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; oncollapse : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Sidebar $p $a $b $o oncollapse (::core::option::Option::Some($crate::kit::tick::ticker($v))); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; onresize : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Sidebar $p $a $b $o onresize (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; onpins : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Sidebar $p $a $b $o onpins (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; hotkey : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o hotkey $v; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; find_key : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o find_key $v; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; recent : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o recent $v; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; pinned : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Sidebar $p $a $b $o pinned $v; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; resize $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Sidebar $p $a $b $o resize; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; search $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Sidebar $p $a $b $o search; $($($r)*)?) };
    (@go $cb:ident Sidebar $p:ident $a:tt $b:tt $o:tt; pins $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Sidebar $p $a $b $o pins; $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Drawer $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt [$($o:tt)*]; at : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Drawer $p $a $b [$($o)* {at $v}]; $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o onclose (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; onsnap : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o onsnap (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o onopen (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; onreset : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o onreset (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; onback : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o onback (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; onprev : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o onprev (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; onnext : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Drawer $p $a $b $o onnext (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Confirm $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onyes : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onyes (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onno : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onno (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onopen (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onrequest : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onrequest (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onsave : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onsave (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onundo : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onundo (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onclose (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; onsecret : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Confirm $p $a $b $o onsecret (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => {{
        $p.busy = $p.busy.or(::core::option::Option::Some(false));
        $crate::__go!(@keep $cb Confirm $p $a $b $o failed ($crate::Maybe::maybe($v)); $($($r)*)?)
    }};
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; type : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o phrase $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; phrase : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o phrase $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; level : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o level $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; hold : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o hold $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; ticks : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o ticks $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; wait : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o wait $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; password : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o password $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; code : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o code $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; approver : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o approver $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; approved : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o approved $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; save : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o save $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; undo : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o undo $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; busy : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o busy $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o done $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; expires : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o expires $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; focus_next : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Confirm $p $a $b $o focus_next $v; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; critical $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o critical; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; hold $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o hold; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; slide $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o slide; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; undo $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o undo; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; enter $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o enter; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; inline $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o inline; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; haptic $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o haptic; $($($r)*)?) };
    (@go $cb:ident Confirm $p:ident $a:tt $b:tt $o:tt; sound $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Confirm $p $a $b $o sound; $($($r)*)?) };
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.items = ::core::option::Option::Some($crate::CmdRows(::std::vec![$(<$crate::CmdRow as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Palette $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; results : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.results = ::core::option::Option::Some($crate::CmdRows(::std::vec![$(<$crate::CmdRow as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Palette $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; onrun : $v:expr $(, $($r:tt)*)?) => {{
        $p.onrun = ::core::option::Option::Some($crate::kit::cmd::ran($v));
        $crate::__go!(@go $cb Palette $p$a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => {{
        $p.onpick = ::core::option::Option::Some($crate::kit::many::lister($v));
        $crate::__go!(@go $cb Palette $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; onsearch : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@cmd_tell $cb Palette $p $a $b $o onsearch $v; $($($r)*)?) };
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; oncreate : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@cmd_tell $cb Palette $p $a $b $o oncreate $v; $($($r)*)?) };
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; onask : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@cmd_tell $cb Palette $p $a $b $o onask $v; $($($r)*)?) };
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; onmove : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@cmd_tell $cb Palette $p $a $b $o onmove $v; $($($r)*)?) };
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => {{
        $p.onopen = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb Palette $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Palette $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => {{
        $p.onclose = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb Palette $p $a $b $o; $($($r)*)?)
    }};
    (@cmd_tell $cb:ident Palette $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($crate::kit::cmd::told($v));
        $crate::__go!(@go $cb Palette $p$a $b $o; $($r)*)
    }};
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Inbox $p $a $b [{open $v} $($o)*]; $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Inbox $p $a $b $o items $crate::kit::inbox::item::InboxRows(::std::vec![$(<$crate::InboxRow as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; items : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Inbox $p $a $b $o items $v; $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onopen ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onread : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onread ($crate::kit::list::flips($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onact : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onact ($crate::kit::list::tells($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onreply : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onreply ($crate::kit::list::tells($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onarchive : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onarchive ($crate::kit::many::lister($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; ondelete : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o ondelete ($crate::kit::many::lister($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onsnooze : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onsnooze ($crate::kit::inbox::room::later($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onundo : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onundo ($crate::kit::many::lister($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onclear : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onclear ($crate::kit::sect::runner($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onmore : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onmore ($crate::kit::sect::runner($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onretry ($crate::kit::sect::runner($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onsettings : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onsettings ($crate::kit::inbox::room::prefer($v)); $($($r)*)?) };
    (@go $cb:ident Inbox $p:ident $a:tt $b:tt $o:tt; onchange : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@tell $cb $p $a $b $o onchange ($crate::kit::inbox::room::changed($v)); $($($r)*)?) };
    (@tell $cb:ident $p:ident $a:tt $b:tt $o:tt $k:ident ($v:expr); $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($v);
        $crate::__go!(@go $cb Inbox $p $a $b $o; $($r)*)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Pop $p $a [$v] $o; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; at : $v:expr $(, $($r:tt)*)?) => {{
        let __placed = $v;
        $crate::__go!(@keep $cb Pop $p $a $b $o at (::core::option::Option::Some((__placed.get(), $crate::kit::sect::bell(move |__new| __placed.set(__new))))); $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; rows : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.rows = ::core::option::Option::Some($crate::kit::pop::PopRows(::std::vec![$(<$crate::PopRow as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; steps : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o steps $crate::kit::pop::PopSteps(::std::vec![$(<$crate::PopStep as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; slots : [$(($d:expr, [$($t:expr),* $(,)?] $(,)?)),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o slots $crate::kit::pop::PopSlots(::std::vec![$((::std::string::ToString::to_string(&$d), ::std::vec![$(::std::string::ToString::to_string(&$t)),*])),*]); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; slots : [$(($d:expr, $t:expr $(,)?)),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o slots $crate::kit::pop::PopSlots(::std::vec![$((::std::string::ToString::to_string(&$d), $crate::Strs::from($t).0)),*]); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; steps : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o steps $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; slots : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o slots $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; pages : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o pages $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; share :$v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o share $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; rename : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o rename $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; link : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o link $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; filter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o filter $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; columns : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o columns $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pop $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => {{
        $p.done = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => {{
        $p.failed = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => {{
        $p.onopen = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onyes : $v:expr $(, $($r:tt)*)?) => {{
        $p.onyes = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onno : $v:expr $(, $($r:tt)*)?) => {{
        $p.onno = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => {{
        $p.onretry = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => {{
        $p.onpick = ::core::option::Option::Some($crate::kit::entry::teller($v));
        $crate::__go!(@go $cb Pop $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pop $p $a $b $o onclose (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onsave : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pop $p $a $b $o onsave (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onsend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pop $p $a $b $o onsend (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onfilter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pop $p $a $b $o onfilter (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onrow : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pop $p $a $b $o onrow (::core::option::Option::Some($crate::kit::list::tells($v))); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; onstep : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pop $p $a $b $o onstep (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; hover $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Pop $p $a $b $o hover; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; feedback $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Pop $p $a $b $o feedback; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; calc $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Pop $p $a $b $o calc; $($($r)*)?) };
    (@go $cb:ident Pop $p:ident $a:tt $b:tt $o:tt; emojis $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Pop $p $a $b $o emojis; $($($r)*)?) };
    (@go $cb:ident Navbar $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.items = ::core::option::Option::Some($crate::NavItems(::std::vec![$(<$crate::NavItem as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Navbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Navbar $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Navbar $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Navbar $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Navbar $p $a $b $o onclose (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Navbar $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Navbar $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Navbar $p:ident $a:tt $b:tt $o:tt; closable $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Navbar $p $a $b $o closable; $($($r)*)?) };
    (@go $cb:ident Navbar $p:ident $a:tt $b:tt $o:tt; hide $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Navbar $p $a $b $o hide; $($($r)*)?) };
    (@go $cb:ident Navbar $p:ident $a:tt $b:tt $o:tt; keys $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Navbar $p $a $b $o keys; $($($r)*)?) };
    (@go $cb:ident Dropdown $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr$(, $($r:tt)*)?) => { $crate::__go!(@go $cb Dropdown $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Tabs $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tabs $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tabs $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tabs $p $a $b $o onclose (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tabs $p:ident $a:tt $b:tt $o:tt; onadd : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tabs $p $a $b $o onadd (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Tabs $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tabs $p $a $b $o items $crate::TabItems(::std::vec![$(<$crate::TabItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Tabbar $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tabbar $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tabbar $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tabbar $p $a $b $o items $crate::TabItems(::std::vec![$(<$crate::TabItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Tabbar $p:ident $a:tt $b:tt $o:tt; actions : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tabbar $p $a $b $o actions $crate::TabItems(::std::vec![$(<$crate::TabItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.items = ::core::option::Option::Some($crate::CrumbSet(::std::vec![$(<$crate::CrumbItem as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Crumbs $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => {{
        $p.onpick = ::core::option::Option::Some($crate::kit::entry::teller($v));
        $crate::__go!(@go $cb Crumbs $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; onpath : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Crumbs $p $a $b $o onpath (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; copy : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Crumbs $p $a $b $o copy $v; $($($r)*)?) };
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; copy $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Crumbs $p $a $b $o copy; $($($r)*)?) };
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; edit $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Crumbs $p $a $b $o edit; $($($r)*)?) };
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; here $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Crumbs $p $a $b $o here; $($($r)*)?) };
    (@go $cb:ident Crumbs $p:ident $a:tt $b:tt $o:tt; keys $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Crumbs $p $a $b $o keys; $($($r)*)?) };
    (@go $cb:ident Dropdown $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Dropdown $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Dropdown $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Dropdown $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Dropdown $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Dropdown $p $a $b $o items $crate::kit::menu::MenuRows(::std::vec![$(<$crate::MenuRow as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Dropdown $p:ident $a:tt $b:tt $o:tt; items : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Dropdown $p $a $b $o items $v; $($($r)*)?) };
    (@go $cb:ident Dropdown $p:ident $a:tt $b:tt $o:tt; by : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Dropdown $p $a $b $o by $v; $($($r)*)?) };
    (@go $cb:ident Dropdown $p:ident $a:tt $b:tt $o:tt; search $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Dropdown $p $a $b $o search; $($($r)*)?) };
    (@go $cb:ident Barmenu $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Barmenu $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Barmenu $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Barmenu $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Barmenu $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Barmenu $p $a $b $o items $crate::kit::menu::MenuRows(::std::vec![$(<$crate::MenuRow as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Barmenu $p:ident $a:tt $b:tt $o:tt; items : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Barmenu $p $a $b $o items $v; $($($r)*)?) };
    (@go $cb:ident Menubar $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Menubar $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Menubar $p:ident $a:tt $b:tt $o:tt; items : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Menubar $p $a $b $o items $v; $($($r)*)?) };
    (@go $cb:ident Menubar $p:ident $a:tt $b:tt $o:tt; search $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Menubar $p $a $b $o search; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Megamenu $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Megamenu $p $a $b $o onpick (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Megamenu $p $a $b $o onopen (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o items $crate::MegaRows(::std::vec![$(<$crate::MegaRow as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; items : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o items $v; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; cards : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o cards $crate::MegaRows(::std::vec![$(<$crate::MegaRow as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; cards : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o cards $v; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; actions : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o actions $crate::MegaRows(::std::vec![$(<$crate::MegaRow as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; actions : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o actions $v; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; sets : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o sets $v; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; tabs : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o tabs $v; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; menus : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o menus $crate::MegaEntries::<Node>(::std::vec![$(<$crate::MegaEntry<Node> as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; menus : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Megamenu $p $a $b $o menus $v; $($($r)*)?) };
    (@go $cb:ident Megamenu $p:ident $a:tt $b:tt $o:tt; search $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Megamenu $p $a $b $o search; $($($r)*)?) };
    (@go $cb:ident MenuItem $p:ident $a:tt $b:tt $o:tt; ask : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb MenuItem $p $a $b $o ask $v; $($($r)*)?) };
    (@go $cb:ident MenuItem $p:ident $a:tt $b:tt $o:tt; ask $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb MenuItem $p $a $b $o ask; $($($r)*)?) };
    (@go $cb:ident MenuItem $p:ident $a:tt $b:tt $o:tt; live $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb MenuItem $p $a $b $o live; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@go $cb Tip $p $a $b [{open $v} $($o)*]; $($($r)*)?)
    };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => {{
        $p.look.words.push("close");
        $crate::__go!(@go $cb Banner $p $a $b [$($o)* {open $v}]; $($($r)*)?)
    }};
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        $p.wear($v);
        $crate::__go!(@go $cb Banner $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Banner $p $a $b $o items $crate::kit::strip::BannerLines(::std::vec![$(<$crate::BannerLine as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; cookies : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Banner $p $a $b $o cookies $crate::kit::strip::Uses(::std::vec![$(<$crate::CookieGroup as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onopen (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onclose (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Ctxmenu $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Ctxmenu $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Ctxmenu $p:ident $a:tt $b:tt $o:tt; onclose :$v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Ctxmenu $p $a $b $o onclose (::core::option::Option::Some($crate::kit::ctx::closes($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onaction :$v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onaction (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onsecond : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onsecond (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; ondone : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o ondone (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onsend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onsend (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onrate : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onrate (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onchoose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onchoose (::core::option::Option::Some($crate::kit::strip::chooser($v))); $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; onturn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Banner $p $a $b $o onturn (::core::option::Option::Some($crate::kit::strip::turner($v))); $($($r)*)?) };
    (@go $cb:ident Toaster $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toaster $p $a $b $o looks $v; $($($r)*)?) };
    (@go $cb:ident Toaster $p:ident $a:tt $b:tt $o:tt; past : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Toaster $p $a $b $o past (::core::option::Option::Some($crate::kit::toast::deck::teller($v))); $($($r)*)?) };
    (@go $cb:ident Toaster $p:ident $a:tt $b:tt $o:tt; draw : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Toaster $p $a $b $o draw (::core::option::Option::Some($crate::kit::toast::deck::drawer($v))); $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Toast $p $a [$v] $o; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt [$($o:tt)*]; color : $v:expr $(, $($r:tt)*)?) => {{
        $p.tint = $crate::kit::toast::Dyed::dyed($v, &mut $p.look);
        $crate::__go!(@go $cb Toast $p $a $b [$($o)* tint]; $($($r)*)?)
    }};
    (@go $cb:ident Toast $p:ident $a:tt $b:tt [$($o:tt)*]; look : $v:expr $(, $($r:tt)*)?) => {{
        $p.looks = $crate::kit::toast::Worn::worn($v, &mut $p.look);
        $crate::__go!(@go $cb Toast $p $a $b [$($o)* looks]; $($($r)*)?)
    }};
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; time : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o time $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; badge : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o badge $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; badge_class : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o badge_class $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; from : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o from $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; stamp : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o stamp $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; avatar : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o avatar $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; image : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o image $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; amount : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o amount $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; date : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o date $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; progress : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o progress $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; steps : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o steps $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; files : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o files $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; rows : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o rows $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; lang : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o lang $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; words : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toast $p $a $b $o words $v; $($($r)*)?) };
    (@go $cb:ident Toast $p:ident $a:tt $b:tt [$($o:tt)*]; size : $v:expr $(, $($r:tt)*)?) => {{
        if let ::core::option::Option::Some(__c) = $crate::Choose::<$crate::Size>::choose($v) { $p.look.size = __c; $p.look.sized = true; }
        $crate::__go!(@go $cb Toast $p $a $b [$($o)* size]; $($($r)*)?)
    }};
    (@go $cb:ident Toast $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Toast $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Spinner $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        ($p.look.color, $p.dye) = $crate::kit::pace::paint::Dyes::dyes($v);
        $crate::__go!(@go $cb Spinner $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Loader $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        ($p.look.color, $p.dye) = $crate::kit::pace::paint::Dyes::dyes($v);
        $crate::__go!(@go $cb Loader $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Loader $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Loader $p $a $b [{open $v} $($o)*]; $($($r)*)?) };
    (@go $cb:ident Loader $p:ident $a:tt $b:tt $o:tt; steps : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.steps = ::core::option::Option::Some($crate::kit::pace::read::PaceStages(::std::vec![$($crate::PaceStage::from($v)),*]));
        $crate::__go!(@go $cb Loader $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Loader $p:ident $a:tt $b:tt $o:tt; steps : $v:expr $(, $($r:tt)*)?) => {{
        $p.steps = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Loader $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Loader $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Loader $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Loader $p:ident $a:tt $b:tt $o:tt; oncancel : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Loader $p $a $b $o oncancel (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Loader $p:ident $a:tt $b:tt [$($o:tt)*]; least : $v:expr $(, $($r:tt)*)?) => {{
        $p.least = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Loader $p $a $b [$($o)* (hold)]; $($($r)*)?)
    }};
    (@go $cb:ident Loader $p:ident $a:tt $b:tt [$($o:tt)*]; focus : $v:expr $(, $($r:tt)*)?) => {{
        $p.focus = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Loader $p $a $b [$($o)* (hold)]; $($($r)*)?)
    }};
    (@go $cb:ident Loader $p:ident $a:tt $b:tt [$($o:tt)*]; finish $(, $($r:tt)*)?) => {{
        $p.look.words.push("finish");
        $crate::__go!(@go $cb Loader $p $a $b [$($o)* (hold)]; $($($r)*)?)
    }};
    (@go $cb:ident Loader $p:ident $a:tt $b:tt [$($o:tt)*]; offline $(, $($r:tt)*)?) => {{
        $p.look.words.push("offline");
        $crate::__go!(@go $cb Loader $p $a $b [$($o)* (net)]; $($($r)*)?)
    }};
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        ($p.look.color, $p.dye) = $crate::kit::pace::paint::Dyes::dyes($v);
        $crate::__go!(@go $cb Skeleton $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => {{
        $p.open = ::core::option::Option::Some($crate::__bone_on!($v));
        $crate::__go!(@go $cb Skeleton $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; ready : $v:expr $(, $($r:tt)*)?) => {{
        $p.open = ::core::option::Option::Some(!$crate::__bone_on!($v));
        $crate::__go!(@go $cb Skeleton $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; as : $v:expr $(, $($r:tt)*)?) => {{
        $p.sample = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Skeleton $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Skeleton $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; like : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Skeleton $p $a $b $o; as: $v, $($($r)*)?) };
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; least : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Skeleton $p $a $b $o least $v; $($($r)*)?) };
    (@go $cb:ident Skeleton $p:ident $a:tt $b:tt $o:tt; min : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Skeleton $p $a $b $o least $v; $($($r)*)?) };
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        ($p.look.color, $p.dye) = $crate::kit::pace::paint::Dyes::dyes($v);
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; onpause : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Progressbar $p $a $b $o onpause (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; onresume : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Progressbar $p $a $b $o onresume (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; oncancel : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Progressbar $p $a $b $o oncancel (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Progressbar $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; onend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Progressbar $p $a $b $o onend (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; ondone : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Progressbar $p $a $b $o ondone (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt [$($o:tt)*]; until : $v:expr $(, $($r:tt)*)?) => {{
        $p.until = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Progressbar $p $a $b [until $($o)*]; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt [$($o:tt)*]; eta $(, $($r:tt)*)?) => {{
        $p.look.words.push("eta");
        $crate::__go!(@go $cb Progressbar $p $a $b [(eta) $($o)*]; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; parts : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.parts = ::core::option::Option::Some($crate::kit::pace::read::PaceParts(::std::vec![$($crate::PacePart::from($v)),*]));
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; rows : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.rows = ::core::option::Option::Some($crate::kit::pace::read::PaceParts(::std::vec![$($crate::PacePart::from($v)),*]));
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; stages : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.stages = ::core::option::Option::Some($crate::kit::pace::read::PaceStages(::std::vec![$($crate::PaceStage::from($v)),*]));
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; marks : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.marks = ::core::option::Option::Some($crate::kit::pace::read::PaceMarks(::std::vec![$($crate::PaceMark::from($v)),*]));
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; zones : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.zones = ::core::option::Option::Some($crate::kit::pace::paint::PaceZones(::std::vec![$($crate::PaceZone::from($v)),*]));
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; aside : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.aside = ::core::option::Option::Some(::std::vec![$(::core::convert::Into::<Node>::into($v)),*]);
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Progressbar $p:ident $a:tt $b:tt $o:tt; aside : $v:expr $(, $($r:tt)*)?) => {{
        $p.aside = ::core::option::Option::Some(::std::vec![::core::convert::Into::<Node>::into($v)]);
        $crate::__go!(@go $cb Progressbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        ($p.look.color, $p.dye) = $crate::kit::pace::paint::Dyes::dyes($v);
        $crate::__go!(@go $cb Readbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; parts : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.parts = ::core::option::Option::Some($crate::kit::reader::ReadParts(::std::vec![$(<$crate::ReadPart as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Readbar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; percent : $v:expr $(, $($r:tt)*)?) => {{
        let __percent = $v;
        $crate::__go!(@keep $cb Readbar $p $a $b $o percent (::core::option::Option::Some($crate::kit::sect::bell(move |__new: f64| __percent.set(::core::convert::From::from(__new))))); $($($r)*)?)
    }};
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; onread : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Readbar $p $a $b $o onread (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; onpart : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Readbar $p $a $b $o onpart (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; onend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Readbar $p $a $b $o onend (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; ondone : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Readbar $p $a $b $o ondone (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Readbar $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; keys $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Readbar $p $a $b $o keys; $($($r)*)?) };
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; spoken $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Readbar $p $a $b $o spoken; $($($r)*)?) };
    (@go $cb:ident Readbar $p:ident $a:tt $b:tt $o:tt; everywhere $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Readbar $p $a $b $o everywhere; $($($r)*)?) };
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        ($p.look.color, $p.dye) = $crate::kit::pace::paint::Dyes::dyes($v);
        $crate::__go!(@go $cb Gauge $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; onend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gauge $p $a $b $o onend (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; ondone : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gauge $p $a $b $o ondone (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt [$($o:tt)*]; until : $v:expr $(, $($r:tt)*)?) => {{
        $p.until = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Gauge $p $a $b [until $($o)*]; $($($r)*)?)
    }};
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; controls $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Gauge $p $a $b $o controls; $($($r)*)?) };
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; compass $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Gauge $p $a $b $o compass; $($($r)*)?) };
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; rings : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.rings = ::core::option::Option::Some($crate::kit::ring::GaugeRings(::std::vec![$($crate::GaugeRing::from($v)),*]));
        $crate::__go!(@go $cb Gauge $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; parts : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.parts = ::core::option::Option::Some($crate::kit::pace::read::PaceParts(::std::vec![$($crate::PacePart::from($v)),*]));
        $crate::__go!(@go $cb Gauge $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Gauge $p:ident $a:tt $b:tt $o:tt; zones : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.zones = ::core::option::Option::Some($crate::kit::pace::paint::PaceZones(::std::vec![$($crate::PaceZone::from($v)),*]));
        $crate::__go!(@go $cb Gauge $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Empty $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb Empty $p $a $b $o open $v; $($($r)*)?) };
    (@go $cb:ident Empty $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@dye $cb Empty $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Status $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb Status $p $a $b $o open $v; $($($r)*)?) };
    (@go $cb:ident Status $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@dye $cb Status $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Alert $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        $crate::kit::alert::item::dye(&mut $p.look.color, &mut $p.tint, $v);
        $crate::__go!(@go $cb Alert $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; loading : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@when $cb Alert $p $a $b $o "loading" $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Alert $p $a $b $o onclose $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; onaction : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Alert $p $a $b $o onaction $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; onsecond : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Alert $p $a $b $o onsecond $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; onundo : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Alert $p $a $b $o onundo $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Alert $p $a $b $o onretry $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; onend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@bell $cb Alert $p $a $b $o onend $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Alert $p $a $b $o onpick (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; ondrop : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Alert $p $a $b $o ondrop (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; time : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o time $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; until : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o until $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; ago : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o ago $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; retry_in : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o retry_in $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; confirm : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o confirm $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; undo : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o undo $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; snooze : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o snooze $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; items : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Alert $p $a $b $o items $v; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; copy $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Alert $p $a $b $o copy; $($($r)*)?) };
    (@go $cb:ident Alert $p:ident $a:tt $b:tt $o:tt; offline $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Alert $p $a $b $o offline; $($($r)*)?) };
    (@go $cb:ident Callout $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        $crate::kit::alert::item::dye(&mut $p.look.color, &mut $p.tint, $v);
        $crate::__go!(@go $cb Callout $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Callout $p:ident $a:tt $b:tt $o:tt; onvote : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Callout $p $a $b $o onvote (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Callout $p:ident $a:tt $b:tt $o:tt; oncheck : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Callout $p $a $b $o oncheck (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Callout $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Callout $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Callout $p:ident $a:tt $b:tt $o:tt; copy $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Callout $p $a $b $o copy; $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.items = ::core::option::Option::Some($crate::FoldRows(::std::vec![$(<$crate::FoldRow<Node> as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Accordion $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Accordion $p $a $b $o done ({ let __ticks = $v; ::core::option::Option::Some($crate::kit::fold::live::tied(move || __ticks.get(), move |__new| __ticks.set(__new))) }); $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Accordion $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; ondone : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Accordion $p $a $b $o ondone (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Accordion $p $a $b $o onopen (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; onvote : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Accordion $p $a $b $o onvote (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Accordion $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; show : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Accordion $p $a $b $o show $v; $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; search $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Accordion $p $a $b $o search; $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; expand $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Accordion $p $a $b $o expand; $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; checklist $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Accordion $p $a $b $o checklist; $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; helpful $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Accordion $p $a $b $o helpful; $($($r)*)?) };
    (@go $cb:ident Accordion $p:ident $a:tt $b:tt $o:tt; arrows $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Accordion $p $a $b $o arrows; $($($r)*)?) };
    (@bell $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@go $cb:ident Marquee $p:ident $a:tt $b:tt $o:tt; drag $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Marquee $p $a $b $o drag; $($($r)*)?) };
    (@go $cb:ident Marquee $p:ident $a:tt $b:tt $o:tt; arrows $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Marquee $p $a $b $o arrows; $($($r)*)?) };
    (@go $cb:ident Marquee $p:ident $a:tt $b:tt $o:tt; onloop : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Marquee $p $a $b $o onloop (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Photo $p:ident $a:tt $b:tt $o:tt; retry $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Photo $p $a $b $o retry; $($($r)*)?) };
    (@go $cb:ident Photo $p:ident $a:tt $b:tt $o:tt; fade $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Photo $p $a $b $o fade; $($($r)*)?) };
    (@go $cb:ident Photo $p:ident $a:tt $b:tt $o:tt; skeleton $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Photo $p $a $b $o skeleton; $($($r)*)?) };
    (@go $cb:ident Photo $p:ident $a:tt $b:tt $o:tt; lens $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Photo $p $a $b $o lens; $($($r)*)?) };
    (@go $cb:ident Photo $p:ident $a:tt $b:tt $o:tt; pan $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Photo $p $a $b $o pan; $($($r)*)?) };
    (@go $cb:ident Photo $p:ident $a:tt $b:tt $o:tt; fallback : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Photo $p $a $b $o fallback $v; $($($r)*)?) };
    (@go $cb:ident Photo $p:ident $a:tt $b:tt $o:tt; before : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Photo $p $a $b $o before $v; $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; ways : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Snippet $p $a $b $o ways $crate::kit::snip::SnipWays(::std::vec![$($crate::SnipWay::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; systems : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Snippet $p $a $b $o systems $crate::kit::snip::SnipWays(::std::vec![$($crate::SnipWay::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; steps : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Snippet $p $a $b $o steps $crate::kit::snip::SnipSteps(::std::vec![$($crate::SnipStep::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; blanks : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Snippet $p $a $b $o blanks $crate::kit::snip::SnipBlanks(::std::vec![$($crate::SnipBlank::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; flags : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Snippet $p $a $b $o flags $crate::kit::snip::SnipFlags(::std::vec![$($crate::SnipFlag::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt [$($o:tt)*]; sync : $v:expr $(, $($r:tt)*)?) => {{
        $p.sync = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Snippet $p $a $b [$($o)* {sync $v}]; $($($r)*)?)
    }};
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; onchange : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Snippet $p $a $b $o onchange (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; oncopy : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Snippet $p $a $b $o oncopy (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; onrun : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Snippet $p $a $b $o onrun (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; onfill : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Snippet $p $a $b $o onfill (::core::option::Option::Some($crate::kit::facts::tells($v))); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Snippet $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Snippet $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Highlight $p:ident $a:tt $b:tt $o:tt; onfix : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Highlight $p $a $b $o onfix (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; onstart : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Typewriter $p $a $b $o onstart (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; onend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Typewriter $p $a $b $o onend (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; onloop : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Typewriter $p $a $b $o onloop (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; ontype : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Typewriter $p $a $b $o ontype (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; onword : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Typewriter $p $a $b $o onword (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; value : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Typewriter $p $a $b $o value $v; $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; controls $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Typewriter $p $a $b $o controls; $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; skip $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Typewriter $p $a $b $o skip; $($($r)*)?) };
    (@go $cb:ident Typewriter $p:ident $a:tt $b:tt $o:tt; sound $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Typewriter $p $a $b $o sound; $($($r)*)?) };
    (@go $cb:ident Highlight $p:ident $a:tt $b:tt $o:tt; tools $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Highlight $p $a $b $o tools; $($($r)*)?) };
    (@go $cb:ident Highlight $p:ident $a:tt $b:tt $o:tt; pen $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Highlight $p $a $b $o pen; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; like : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {like $v}]; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; save : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {save $v}]; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; flip : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {flip $v}]; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; expand : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {expand $v}]; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; collapse : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {collapse $v}]; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; select : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {select $v}]; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; dismiss : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {dismiss $v}]; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt [$($o:tt)*]; pick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Card $p $a $b [$($o)* {pick $v}]; $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt [$($o:tt)*]; sync : $v:expr $(, $($r:tt)*)?) => {{
        $p.sync = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Codeblock $p $a $b [$($o)* {sync $v}]; $($($r)*)?)
    }};
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; error :$v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o error $v; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt $o:tt; compare : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Card $p $a $b $o compare $v; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt $o:tt; menu : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Card $p $a $b $o menu $v; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => {{
        $p.error = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Card $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Card $p:ident $a:tt $b:tt $o:tt; pick $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Card $p $a $b $o pick; $($($r)*)?) };
    (@go $cb:ident Card $p:ident $a:tt $b:tt $o:tt; modal $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Card $p $a $b $o modal; $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Lightbox $p $a $b $o items $crate::kit::lightbox::BoxItems(::std::vec![$(<$crate::BoxItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Lightbox $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt [$($o:tt)*]; at : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Lightbox $p $a $b [$($o)* {at $v}]; $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt [$($o:tt)*]; liked : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Lightbox $p $a $b [$($o)* {liked $v}]; $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Lightbox $p $a $b $o onopen (::core::option::Option::Some($crate::kit::gallery::opens($v))); $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt $o:tt; onchange : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Lightbox $p $a $b $o onchange (::core::option::Option::Some($crate::kit::gallery::opens($v))); $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Lightbox $p $a $b $o onclose (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt $o:tt; onlike : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Lightbox $p $a $b $o onlike (::core::option::Option::Some($crate::kit::gallery::likes($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; images : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Gallery $p $a $b $o images $crate::kit::gallery::GalleryShots(::std::vec![$(<$crate::Pictured as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt [$($o:tt)*]; chosen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Gallery $p $a $b [$($o)* {chosen $v}]; $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt [$($o:tt)*]; order : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Gallery $p $a $b [$($o)* {order $v}]; $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt [$($o:tt)*]; tag : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Gallery $p $a $b [$($o)* {tag $v}]; $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt [$($o:tt)*]; liked : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Gallery $p $a $b [$($o)* {liked $v}]; $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; onlike : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o onlike (::core::option::Option::Some($crate::kit::gallery::likes($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; ondelete : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o ondelete (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; onorder : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o onorder (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; onselect : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o onselect (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o onopen (::core::option::Option::Some($crate::kit::gallery::opens($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; oncover : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o oncover (::core::option::Option::Some($crate::kit::gallery::bells($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; onact : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o onact (::core::option::Option::Some($crate::kit::gallery::asks($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; onmore : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o onmore (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Gallery $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Testimonial $p:ident $a:tt $b:tt $o:tt; video : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Testimonial $p $a $b $o video $v; $($($r)*)?) };
    (@go $cb:ident Testimonial $p:ident $a:tt $b:tt $o:tt; audio : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Testimonial $p $a $b $o audio $v; $($($r)*)?) };
    (@go $cb:ident Testimonial $p:ident $a:tt $b:tt $o:tt; result : ($n:expr, $v:expr) $(, $($r:tt)*)?) => {{
        $p.result = ::core::option::Option::Some(::core::convert::Into::into([($n, $v)]));
        $crate::__go!(@go $cb Testimonial $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Testimonial $p:ident $a:tt $b:tt $o:tt; onlike : $v:expr $(, $($r:tt)*)?) => {{
        $p.onlike = ::core::option::Option::Some($crate::kit::praise::item::voter($v));
        $crate::__go!(@go $cb Testimonial $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Testimonial $p:ident $a:tt $b:tt $o:tt; onhelpful : $v:expr $(, $($r:tt)*)?) => {{
        $p.onhelpful = ::core::option::Option::Some($crate::kit::praise::item::voter($v));
        $crate::__go!(@go $cb Testimonial $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; onlike : $v:expr $(, $($r:tt)*)?) => {{
        $p.onlike = ::core::option::Option::Some($crate::kit::praise::item::voter($v));
        $crate::__go!(@go $cb Testimonials $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; onhelpful : $v:expr $(, $($r:tt)*)?) => {{
        $p.onhelpful = ::core::option::Option::Some($crate::kit::praise::item::voter($v));
        $crate::__go!(@go $cb Testimonials $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => {{
        $p.onpick = ::core::option::Option::Some($crate::kit::entry::teller($v));
        $crate::__go!(@go $cb Testimonials $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; filter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Testimonials $p $a $b $o filter $v; $($($r)*)?) };
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; filter $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Testimonials $p $a $b $o filter; $($($r)*)?) };
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; search $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Testimonials $p $a $b $o search; $($($r)*)?) };
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; sort $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Testimonials $p $a $b $o sort; $($($r)*)?) };
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; stack $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Testimonials $p $a $b $o stack; $($($r)*)?) };
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; spotlight $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Testimonials $p $a $b $o spotlight; $($($r)*)?) };
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; orbit $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Testimonials $p $a $b $o orbit; $($($r)*)?) };
    (@go $cb:ident Testimonials $p:ident $a:tt $b:tt $o:tt; logos $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Testimonials $p $a $b $o logos; $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cards $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; yes : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cards $p $a $b $o yes (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; no : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cards $p $a $b $o no (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; filter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Cards $p $a $b $o filter $v; $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; loop $(, $($r:tt)*)?) => {{
        $p.look.words.push("loop");
        $crate::__go!(@go $cb Cards $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; stack $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Cards $p $a $b $o stack; $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; pick $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Cards $p $a $b $o pick; $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; filter $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Cards $p $a $b $o filter; $($($r)*)?) };
    (@go $cb:ident Cards $p:ident $a:tt $b:tt $o:tt; sortable $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Cards $p $a $b $o sortable; $($($r)*)?) };
    (@go $cb:ident Pricing $p:ident $a:tt $b:tt $o:tt; features : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pricing $p $a $b $o features $crate::kit::pricing::deal::IncludedList(::std::vec![$(<$crate::Included as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Pricing $p:ident $a:tt $b:tt $o:tt; limits : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pricing $p $a $b $o limits $crate::kit::pricing::deal::Limits(::std::vec![$(<$crate::kit::pricing::deal::Limit as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Pricing $p:ident $a:tt $b:tt $o:tt; ends : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pricing $p $a $b $o ends $v; $($($r)*)?) };
    (@go $cb:ident Pricing $p:ident $a:tt $b:tt $o:tt; select : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pricing $p $a $b $o select $v; $($($r)*)?) };
    (@go $cb:ident Pricing $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pricing $p $a $b $o onpick (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; plans : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o plans $crate::kit::pricing::deal::Plans(::std::vec![$(<$crate::Plan as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; periods : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o periods $crate::kit::pricing::deal::Periods(::std::vec![$(<$crate::kit::pricing::cash::Period as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; currencies : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o currencies $crate::kit::pricing::deal::Tenders(::std::vec![$(<$crate::kit::pricing::cash::Tender as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; usage : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o usage $crate::kit::pricing::deal::Usages(::std::vec![$(<$crate::Usage as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; addons : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o addons $crate::kit::pricing::deal::Addons(::std::vec![$(<$crate::Addon as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; coupons : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o coupons $crate::kit::pricing::deal::Coupons(::std::vec![$(<$crate::Coupon as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; compare : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o compare $crate::kit::pricing::deal::Specs(::std::vec![$(<$crate::Spec as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; recommend : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o recommend $crate::kit::pricing::deal::Questions(::std::vec![$(<$crate::Question as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; onchoose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb PlanSet $p $a $b $o onchoose (::core::option::Option::Some($crate::kit::pricing::deal::dealer($v))); $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt [$($o:tt)*]; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Kbdhelp $p $a $b [$($o)* {open $v}]; $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt $o:tt; rows : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Kbdhelp $p $a $b $o rows $crate::kit::cheat::KbdRows(::std::vec![$($crate::KbdRow::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt $o:tt; onchange : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kbdhelp $p $a $b $o onchange (::core::option::Option::Some($crate::kit::cheat::changer($v))); $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt $o:tt; onrun : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kbdhelp $p $a $b $o onrun (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kbdhelp $p $a $b $o onopen (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt $o:tt; onclose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kbdhelp $p $a $b $o onclose (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Keys $p:ident $a:tt $b:tt $o:tt; onchange : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Keys $p $a $b $o onchange (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; onchange : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb PlanSet $p $a $b $o onchange (::core::option::Option::Some($crate::kit::pricing::deal::dealer($v))); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; onorder : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb PlanSet $p $a $b $o onorder (::core::option::Option::Some($crate::kit::pricing::deal::dealer($v))); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; oncoupon : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb PlanSet $p $a $b $o oncoupon (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; coupon_error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb PlanSet $p $a $b $o coupon_error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; applied : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb PlanSet $p $a $b $o applied (::core::convert::Into::into($v)); $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt [$($o:tt)*]; bind_period : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb PlanSet $p $a $b [$($o)* {period $v}]; $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt [$($o:tt)*]; bind_seats : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb PlanSet $p $a $b [$($o)* {seats $v}]; $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt [$($o:tt)*]; bind_currency : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb PlanSet $p $a $b [$($o)* {currency $v}]; $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt [$($o:tt)*]; bind_addons : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb PlanSet $p $a $b [$($o)* {addons $v}]; $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb PlanSet $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident PlanSet $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb PlanSet $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; periods : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stat $p $a $b $o periods $crate::kit::stat::set::Metrics(::std::vec![$(<$crate::Metric as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; periods : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stat $p $a $b $o periods $v; $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; $k:ident : [$(($n:expr, $v:expr)),+ $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stat $p $a $b $o $k $crate::kit::stat::meter::Shares(::std::vec![$($crate::kit::stat::meter::Share::from(($n, $v))),+]); $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; until : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stat $p $a $b $o until $v; $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; select : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stat $p $a $b $o select $v; $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; units : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stat $p $a $b $o units $v; $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stat $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; onrefresh : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stat $p $a $b $o onrefresh (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stat $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; onperiod : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stat $p $a $b $o onperiod (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; ongoal : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stat $p $a $b $o ongoal (::core::option::Option::Some($crate::kit::stat::setter($v))); $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; onpin : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stat $p $a $b $o onpin (::core::option::Option::Some($crate::kit::stat::pinner($v))); $($($r)*)?) };
    (@go $cb:ident Stat $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Stat $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident StatSet $p:ident $a:tt $b:tt $o:tt; metrics : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb StatSet $p $a $b $o metrics $crate::kit::stat::set::Metrics(::std::vec![$(<$crate::Metric as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident StatSet $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb StatSet $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident StatSet $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb StatSet $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Steps $p $a $b $o items (::core::option::Option::Some($crate::StepItems(::std::vec![$(<$crate::StepFull<Node> as ::core::convert::From<_>>::from($v)),*]))); $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Steps $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Steps $p $a $b $o check (::core::option::Option::Some($crate::kit::sect::judge($v))); $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Steps $p $a $b $o change (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; onnext : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Steps $p $a $b $o onnext (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; onskip : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Steps $p $a $b $o onskip (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; onfinish : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Steps $p $a $b $o onfinish (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Steps $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; clickable $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Steps $p $a $b $o clickable; $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; linear $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Steps $p $a $b $o linear; $($($r)*)?) };
    (@go $cb:ident Steps $p:ident $a:tt $b:tt $o:tt; wizard $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Steps $p $a $b $o wizard; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Timeline $p $a $b $o items (::core::option::Option::Some($crate::kit::line::Lines(::std::vec![$(<$crate::kit::line::Filled<Node> as ::core::convert::From<_>>::from($v)),*]))); $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Timeline $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; filter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Timeline $p $a $b $o filter $v; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Timeline $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; story $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Timeline $p $a $b $o story; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; filter $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Timeline $p $a $b $o filter; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; pick $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Timeline $p $a $b $o pick; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; fresh $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Timeline $p $a $b $o fresh; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; sortable $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Timeline $p $a $b $o sortable; $($($r)*)?) };
    (@go $cb:ident Timeline $p:ident $a:tt $b:tt $o:tt; search $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Timeline $p $a $b $o search; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt [$($o:tt)*]; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Chip $p $a $b [$($o)* { $v }]; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; on_text : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o on_text $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; pick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o pick $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; copy : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o copy $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; field : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o field $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; menu : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o menu $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; confirm : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o confirm $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; hold : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o hold $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; hotkey : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o hotkey $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; name : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Chip $p $a $b $o name $v; $($($r)*)?) };
    (@go $cb:ident Chip $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Chip $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; moved : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o moved (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; added : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o added (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; removed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o removed (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; act : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o act (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Chips $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Chips $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt [$($o:tt)*]; row : $v:expr$(, $($r:tt)*)?) => { $crate::__go!(@go $cb Formset $p $a $b [$($o)* {row $v}]; $($($r)*)?) };
    (@go $cb:ident Avatar $p:ident $a:tt $b:tt $o:tt; size : $v:expr $(, $($r:tt)*)?) => {{
        $p.px = $crate::kit::face::Scale::scale($v, &mut $p.look).or($p.px);
        $crate::__go!(@go $cb Avatar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Avatar $p:ident $a:tt $b:tt $o:tt; menu : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Avatar $p $a $b $o menu $v; $($($r)*)?) };
    (@go $cb:ident Avatar $p:ident $a:tt $b:tt $o:tt; edit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Avatar $p $a $b $o edit $v; $($($r)*)?) };
    (@go $cb:ident Avatar $p:ident $a:tt $b:tt $o:tt; edit $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Avatar $p $a $b $o edit; $($($r)*)?) };
    (@go $cb:ident Avatar $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => {{
        $p.change = ::core::option::Option::Some($crate::kit::entry::teller($v));
        $crate::__go!(@go $cb Avatar $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; onclick : $($r:tt)*) => {{
        $p.look.words.push("press");
        $crate::__go!(@ev $cb Badge $p $a $b $o [onclick :]; $($r)*)
    }};
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; copy : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Badge $p $a $b $o copy $v; $($($r)*)?) };
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; copy $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Badge $p $a $b $o copy; $($($r)*)?) };
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; until : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Badge $p $a $b $o until $v; $($($r)*)?) };
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; expires : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Badge $p $a $b $o expires $v; $($($r)*)?) };
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; until_seen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Badge $p $a $b $o until_seen $v; $($($r)*)?) };
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Badge $p $a $b $o remember $v; $($($r)*)?) };
    (@go $cb:ident Badge $p:ident $a:tt $b:tt $o:tt; finish : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Badge $p $a $b $o finish (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt [$($o:tt)*]; row : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@go $cb Formset $p $a $b [$($o)* {row $v}]; $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Formset $p $a $b $o open $v; $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Formset $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt [$($o:tt)*]; color : $v:expr $(, $($r:tt)*)?) => {{
        $p.look.color = $crate::Choose::<$crate::Color>::choose($v).or($p.look.color);
        $crate::__go!(@go $cb Formset $p $a $b [$($o)* color]; $($($r)*)?)
    }};
    (@go $cb:ident Formset $p:ident $a:tt $b:tt [$($o:tt)*]; size : $v:expr $(, $($r:tt)*)?) => {{
        $p.look.size = $crate::Choose::<$crate::Size>::choose($v).unwrap_or($p.look.size);
        $crate::__go!(@go $cb Formset $p $a $b [$($o)* size]; $($($r)*)?)
    }};
    (@go $cb:ident Formset $p:ident $a:tt $b:tt [$($o:tt)*]; radius : $v:expr $(, $($r:tt)*)?) => {{
        $p.look.radius = $crate::Choose::<$crate::Radius>::choose($v).or($p.look.radius);
        $crate::__go!(@go $cb Formset $p $a $b [$($o)* radius]; $($($r)*)?)
    }};
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Formset $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; required : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@must $cb Formset $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; note : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o note ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o change (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; moved : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o moved (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; toggled : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o toggled (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o check (::core::option::Option::Some($crate::kit::sect::judge($v))); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; save : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o save (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; discard : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o discard (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; finish : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Formset $p $a $b $o finish (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Features $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Features $p $a $b $o open $v; $($($r)*)?) };
    (@go $cb:ident HoverCard $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => {{
        $p.onopen = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb HoverCard $p $a [wake] $o; $($($r)*)?)
    }};
    (@go $cb:ident HoverCard $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => {{
        $p.onretry = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb HoverCard $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident HoverCard $p:ident $a:tt $b:tt $o:tt; onact : $v:expr $(, $($r:tt)*)?) => {{
        $p.onact = ::core::option::Option::Some($crate::kit::tick::ticker($v));
        $crate::__go!(@go $cb HoverCard $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident HoverCard $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => {{
        $p.failed = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb HoverCard $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; open : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@go $cb $P $p $a $b [$v]; $($($r)*)?)
    };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; class : $v:expr $(, $($r:tt)*)?) => {{
        $p.look.class = ::core::option::Option::Some(::core::convert::Into::<::std::string::String>::into($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; id : $v:expr $(, $($r:tt)*)?) => {{
        $p.look.id = ::core::option::Option::Some(::core::convert::Into::<::std::string::String>::into($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        $p.wear($v);
        $crate::__go!(@go $cb Errors $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; color : $v:expr $(, $($r:tt)*)?) => {{
        if let ::core::option::Option::Some(__c) = $crate::Choose::<$crate::Color>::choose($v) { $p.look.color = ::core::option::Option::Some(__c); }
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Heading $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Heading $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Check $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Check $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb CheckGroup $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Check $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Check $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb CheckGroup $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Segment $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Slider $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Segment $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Slider $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Range $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Range $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt [$($o:tt)*]; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Stars $p $a $b [$($o)* rich] $v; $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Stars $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; required : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@must $cb Stars $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Radios $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Switch $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@paint $cb Switch $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Radios $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Switch $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@still $cb Switch $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident Switch $p:ident $a:tt $b:tt $o:tt; required : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@must $cb Switch $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; required : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@must $cb CheckGroup $p $a $b $o $v; $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; required $(, $($r:tt)*)?) => { $crate::__go!(@must $cb CheckGroup $p $a $b $o true; $($($r)*)?) };
    (@must $cb:ident $P:ident $p:ident $a:tt $b:tt [$($o:tt)*] $v:expr; $($r:tt)*) => {{
        let __on: bool = ::core::convert::Into::into($v);
        if __on { $p.look.set_in("required", $crate::kit::$P::<()>::WORDS); }
        $crate::__go!(@go $cb $P $p $a $b [$($o)* must]; $($r)*)
    }};
    (@paint $cb:ident $P:ident $p:ident $a:tt $b:tt [$($o:tt)*] $v:expr; $($r:tt)*) => {{
        if let ::core::option::Option::Some(__c) = $crate::Choose::<$crate::Variant>::choose($v) { $p.look.variant = ::core::option::Option::Some(__c); }
        $crate::__go!(@go $cb $P $p $a $b [$($o)* look]; $($r)*)
    }};
    (@still $cb:ident $P:ident $p:ident $a:tt $b:tt [$($o:tt)*] $v:expr; $($r:tt)*) => {{
        let __on: bool = ::core::convert::Into::into($v);
        if __on { $p.look.set_in("readonly", $crate::kit::$P::<()>::WORDS); }
        $crate::__go!(@go $cb $P $p $a $b [$($o)* readonly]; $($r)*)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; look : $v:expr $(, $($r:tt)*)?) => {{
        if let ::core::option::Option::Some(__c) = $crate::Choose::<$crate::Variant>::choose($v) { $p.look.variant = ::core::option::Option::Some(__c); }
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; size : $v:expr $(, $($r:tt)*)?) => {{
        if let ::core::option::Option::Some(__c) = $crate::Choose::<$crate::Size>::choose($v) { $p.look.size = __c; $p.look.sized = true; }
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; radius : $v:expr $(, $($r:tt)*)?) => {{
        if let ::core::option::Option::Some(__c) = $crate::Choose::<$crate::Radius>::choose($v) { $p.look.radius = ::core::option::Option::Some(__c); }
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onclick : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onclick :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondblclick : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondblclick :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncontextmenu : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncontextmenu :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onmousedown : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onmousedown :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onmouseup : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onmouseup :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onmousemove : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onmousemove :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onmouseover : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onmouseover :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onmouseout : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onmouseout :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onmouseenter : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onmouseenter :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onmouseleave : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onmouseleave :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointerdown : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointerdown :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointerup : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointerup :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointermove : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointermove :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointerover : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointerover :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointerout : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointerout :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointerenter : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointerenter :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointerleave : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointerleave :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpointercancel : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpointercancel :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ongotpointercapture : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ongotpointercapture :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onlostpointercapture : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onlostpointercapture :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onwheel : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onwheel :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontouchstart : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontouchstart :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontouchmove : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontouchmove :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontouchend : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontouchend :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontouchcancel : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontouchcancel :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onkeydown : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onkeydown :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onkeyup : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onkeyup :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onkeypress : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onkeypress :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onfocus : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onfocus :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onblur : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onblur :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onfocusin : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onfocusin :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onfocusout : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onfocusout :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oninput : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oninput :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onchange : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onchange :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onsubmit : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onsubmit :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onreset : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onreset :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oninvalid : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oninvalid :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onselect : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onselect :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onbeforeinput : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onbeforeinput :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncopy : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncopy :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncut : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncut :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpaste : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpaste :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondrag : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondrag :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondragstart : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondragstart :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondragend : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondragend :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondragenter : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondragenter :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondragleave : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondragleave :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondragover : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondragover :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondrop : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondrop :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onscroll : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onscroll :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onscrollend : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onscrollend :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onload : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onload :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onerror : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onerror :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onabort : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onabort :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onplay : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onplay :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpause : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onpause :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onplaying : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onplaying :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onended : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onended :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontimeupdate : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontimeupdate :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onvolumechange : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onvolumechange :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onseeking : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onseeking :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onseeked : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onseeked :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onloadedmetadata : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onloadedmetadata :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onloadeddata : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onloadeddata :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncanplay : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncanplay :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncanplaythrough : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncanplaythrough :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onwaiting : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onwaiting :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onratechange : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onratechange :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ondurationchange : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ondurationchange :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onprogress : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onprogress :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onemptied : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onemptied :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onstalled : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onstalled :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onsuspend : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onsuspend :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onanimationstart : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onanimationstart :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onanimationend : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onanimationend :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onanimationiteration : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onanimationiteration :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontransitionstart : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontransitionstart :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontransitionend : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontransitionend :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontransitionrun : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontransitionrun :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontransitioncancel : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontransitioncancel :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; ontoggle : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [ontoggle :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onclose : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onclose :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncancel : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncancel :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncompositionstart : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncompositionstart :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncompositionupdate : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncompositionupdate :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; oncompositionend : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [oncompositionend :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onfullscreenchange : $($r:tt)*) => { $crate::__go!(@ev $cb $P $p $a $b $o [onfullscreenchange :]; $($r)*) };
    (@go $cb:ident $P:ident $p:ident [$($a:tt)*] $b:tt $o:tt; $k:ident $(- $m:ident)+ : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@go $cb $P $p [$($a)* $k $(- $m)+ : $v,] $b $o; $($($r)*)?)
    };
    (@go $cb:ident $P:ident $p:ident [$($a:tt)*] $b:tt $o:tt; $k:literal : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@go $cb $P $p [$($a)* $k : $v,] $b $o; $($($r)*)?)
    };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => {{
        $p.error = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; disabled : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@when $cb $P $p $a $b $o "disabled" $v; $($($r)*)?)
    };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; required : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@when $cb $P $p $a $b $o "required" $v; $($($r)*)?)
    };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; readonly : $v:expr $(, $($r:tt)*)?) => {
        $crate::__go!(@when $cb $P $p $a $b $o "readonly" $v; $($($r)*)?)
    };
    (@when $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $w:literal $v:expr; $($r:tt)*) => {{
        const _: () = $crate::must($crate::kit::$P::<()>::WORDS, $w);
        let __on: bool = ::core::convert::Into::into($v);
        if __on { $p.look.set_in($w, $crate::kit::$P::<()>::WORDS); }
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; hotkey : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b hotkey; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; hold : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b hold; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; confirm : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b confirm; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; undo : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b undo; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; cooldown : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b cooldown; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; auto : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b auto; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; copy : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b copy; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; share : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b share; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; say : $($r:tt)*) => { $crate::__go!(@smart $cb $p $a $b say; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; once $(, $($r:tt)*)?) => { $crate::__go!(@word $cb $p $a $b "once"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; repeat $(, $($r:tt)*)?) => { $crate::__go!(@word $cb $p $a $b "repeat"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; no_double $(, $($r:tt)*)?) => { $crate::__go!(@word $cb $p $a $b "no_double"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; haptic $(, $($r:tt)*)?) => { $crate::__go!(@word $cb $p $a $b "haptic"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; sound $(, $($r:tt)*)?) => { $crate::__go!(@word $cb $p $a $b "sound"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; online $(, $($r:tt)*)?) => { $crate::__go!(@word $cb $p $a $b "online"; $($($r)*)?) };
    (@go $cb:ident Btns $p:ident $a:tt $b:tt $o:tt; more : $v:expr $(, $($r:tt)*)?) => {{
        $p.more = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Btns $p $a $b [more]; $($($r)*)?)
    }};
    (@go $cb:ident Btn $p:ident [$($a:tt)*] $b:tt $o:tt; theme : $v:expr $(, $($r:tt)*)?) => {{
        let __mark = $crate::__theme!($cb $p $v);
        $crate::__go!(@go $cb Btn $p [$($a)* "data-theme-switch": __mark,] $b [smart]; $($($r)*)?)
    }};
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; motion : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o motion; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; swap : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o swap; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; liquid $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "liquid"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; sparkle $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "sparkle"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; jelly $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "jelly"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; glitch $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "glitch"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; appear $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "appear"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; fill $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "fill"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; sub : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o sub; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; picture : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o picture; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; badge : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o badge; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; keys : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o keys; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; tip : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o tip; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; download : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o download; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; progress : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o progress; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; done : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o done; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; failed : $($r:tt)*) => { $crate::__go!(@rich $cb $p $a $b $o failed; $($r)*) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; ripple $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "ripple"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; spotlight $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "spotlight"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; tilt $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "tilt"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; magnetic $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "magnetic"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; beam $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "beam"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; aurora $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "aurora"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; pulse $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "pulse"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; shimmer $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "shimmer"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; neon $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "neon"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; burst $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "burst"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; roll $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "roll"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; expand $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "expand"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; dot $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "dot"; $($($r)*)?) };
    (@go $cb:ident Btn $p:ident $a:tt $b:tt $o:tt; touch $(, $($r:tt)*)?) => { $crate::__go!(@fancy $cb $p $a $b $o "touch"; $($($r)*)?) };
    (@rich $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident; $v:expr $(, $($r:tt)*)?) => {{
        $p.$k = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Btn $p $a $b [$($o)* rich]; $($($r)*)?)
    }};
    (@fancy $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $w:literal; $($r:tt)*) => {{
        $p.look.words.push($w);
        $crate::__go!(@go $cb Btn $p $a $b [$($o)* rich]; $($r)*)
    }};
    (@smart $cb:ident $p:ident $a:tt $b:tt $k:ident; $v:expr $(, $($r:tt)*)?) => {{
        $p.$k = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Btn $p $a $b [smart]; $($($r)*)?)
    }};
    (@word $cb:ident $p:ident $a:tt $b:tt $w:literal; $($r:tt)*) => {{
        $p.look.words.push($w);
        $crate::__go!(@go $cb Btn $p $a $b [smart]; $($r)*)
    }};
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; hotkey : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o hotkey; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; hold : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o hold; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; confirm : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o confirm; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; undo : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o undo; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; cooldown : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o cooldown; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; auto : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o auto; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; copy : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o copy; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; share : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o share; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; say : $($r:tt)*) => { $crate::__go!(@job $cb $p $a $b $o say; $($r)*) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; once $(, $($r:tt)*)?) => { $crate::__go!(@duty $cb $p $a $b $o "once"; $($($r)*)?) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; repeat $(, $($r:tt)*)?) => { $crate::__go!(@duty $cb $p $a $b $o "repeat"; $($($r)*)?) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; no_double $(, $($r:tt)*)?) => { $crate::__go!(@duty $cb $p $a $b $o "no_double"; $($($r)*)?) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; haptic $(, $($r:tt)*)?) => { $crate::__go!(@duty $cb $p $a $b $o "haptic"; $($($r)*)?) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; sound $(, $($r:tt)*)?) => { $crate::__go!(@duty $cb $p $a $b $o "sound"; $($($r)*)?) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt $o:tt; online $(, $($r:tt)*)?) => { $crate::__go!(@duty $cb $p $a $b $o "online"; $($($r)*)?) };
    (@go $cb:ident Fab $p:ident $a:tt $b:tt [$($o:tt)*]; drag $(, $($r:tt)*)?) => {{
        $p.look.words.push("drag");
        $crate::__go!(@go $cb Fab $p $a $b [drag $($o)*]; $($($r)*)?)
    }};
    (@go $cb:ident Fab $p:ident [$($a:tt)*] $b:tt [$($o:tt)*]; theme : $v:expr $(, $($r:tt)*)?) => {{
        let __mark = $crate::__theme!($cb $p $v);
        $crate::__go!(@go $cb Fab $p [$($a)* "data-theme-switch": __mark,] $b [$($o)* smart]; $($($r)*)?)
    }};
    (@job $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident; $v:expr $(, $($r:tt)*)?) => {{
        $p.$k = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Fab $p $a $b [$($o)* smart]; $($($r)*)?)
    }};
    (@duty $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $w:literal; $($r:tt)*) => {{
        $p.look.words.push($w);
        $crate::__go!(@go $cb Fab $p $a $b [$($o)* smart]; $($r)*)
    }};
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; copy : $($r:tt)*) => { $crate::__go!(@trip $cb $p $a $b copy; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; share : $($r:tt)*) => { $crate::__go!(@trip $cb $p $a $b share; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; hotkey : $($r:tt)*) => { $crate::__go!(@trip $cb $p $a $b hotkey; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; leave : $($r:tt)*) => { $crate::__go!(@trip $cb $p $a $b leave; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; auto : $($r:tt)*) => { $crate::__go!(@trip $cb $p $a $b auto; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; end : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o end; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; motion : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o motion; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; text_class : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o text_class; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; sub : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o sub; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; picture : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o picture; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; badge : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o badge; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; tip : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o tip; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; keys : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o keys; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; preview : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o preview; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; preview_text : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o preview_text; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; preview_picture : $($r:tt)*) => { $crate::__go!(@part $cb $p $a $b $o preview_picture; $($r)*) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; card $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "card"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; roll $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "roll"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; dot $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "dot"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; arrow $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "arrow"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; back $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "back"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; ripple $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "ripple"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; spotlight $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "spotlight"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; tilt $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "tilt"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; magnetic $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "magnetic"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; beam $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "beam"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; glint $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "glint"; $($($r)*)?) };
    (@go $cb:ident Linkto $p:ident $a:tt $b:tt $o:tt; sparkle $(, $($r:tt)*)?) => { $crate::__go!(@extra $cb $p $a $b $o "sparkle"; $($($r)*)?) };
    (@part $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident; $v:expr $(, $($r:tt)*)?) => {{
        $p.$k = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Linkto $p $a $b [$($o)* rich]; $($($r)*)?)
    }};
    (@extra $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $w:literal; $($r:tt)*) => {{
        $p.look.words.push($w);
        $crate::__go!(@go $cb Linkto $p $a $b [$($o)* rich]; $($r)*)
    }};
    (@trip $cb:ident $p:ident $a:tt $b:tt $k:ident; $v:expr $(, $($r:tt)*)?) => {{
        $p.$k = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Linkto $p $a $b [smart]; $($($r)*)?)
    }};
    (@go $cb:ident ToggleBtn $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb ToggleBtn $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident ToggleBtn $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb ToggleBtn $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident CopyBtn $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb CopyBtn $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident CopyBtn $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb CopyBtn $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Otp $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => {{
        $p.check = ::core::option::Option::Some($crate::kit::entry::checker($v));
        $crate::__go!(@go $cb Otp $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Otp $p:ident $a:tt $b:tt $o:tt; done : $($r:tt)*) => { $crate::__go!(@call $cb $p $a $b $o done; $($r)*) };
    (@go $cb:ident Otp $p:ident $a:tt $b:tt $o:tt; expired : $($r:tt)*) => { $crate::__go!(@call $cb $p $a $b $o expired; $($r)*) };
    (@go $cb:ident Otp $p:ident $a:tt $b:tt $o:tt; resend : $($r:tt)*) => { $crate::__go!(@call $cb $p $a $b $o resend; $($r)*) };
    (@go $cb:ident Otp $p:ident $a:tt $b:tt $o:tt; onchannel : $($r:tt)*) => { $crate::__go!(@call $cb $p $a $b $o onchannel; $($r)*) };
    (@go $cb:ident Otp $p:ident $a:tt $b:tt $o:tt; edit : $($r:tt)*) => { $crate::__go!(@call $cb $p $a $b $o edit; $($r)*) };
    (@go $cb:ident Otp $p:ident $a:tt $b:tt $o:tt; unlock : $($r:tt)*) => { $crate::__go!(@call $cb $p $a $b $o unlock; $($r)*) };
    (@call $cb:ident $p:ident $a:tt $b:tt $o:tt $k:ident; $v:expr $(, $($r:tt)*)?) => {{
        $p.$k = ::core::option::Option::Some($crate::kit::entry::teller($v));
        $crate::__go!(@go $cb Otp $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Password $p:ident $a:tt $b:tt $o:tt; $($r:tt)+) => { $crate::__pw_go!($cb $p $a $b $o; $($r)+) };
    (@go $cb:ident Field $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@give $cb $p $a $b $o check ($crate::kit::entry::checker($v)); $($($r)*)?) };
    (@go $cb:ident Field $p:ident $a:tt $b:tt $o:tt; enter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@give $cb $p $a $b $o enter ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Field $p:ident $a:tt $b:tt $o:tt; settle : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@give $cb $p $a $b $o settle ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Field $p:ident $a:tt $b:tt $o:tt; onunit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@give $cb $p $a $b $o onunit ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o change $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; trying : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o trying $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; opened : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o opened $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; closed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o closed $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; made : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o made $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; search : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o search $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; more : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o more $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; retry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o retry $v; $($($r)*)?) };
    (@go $cb:ident Selectbox $p:ident $a:tt $b:tt $o:tt; act : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Selectbox $p $a $b $o act $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o change $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; trying : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o trying $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; opened : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o opened $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; closed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o closed $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; made : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o made $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; search : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o search $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; more : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o more $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; retry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o retry $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; act : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Combo $p $a $b $o act $v; $($($r)*)?) };
    (@go $cb:ident Combo $p:ident $a:tt $b:tt $o:tt; suggest : $v:expr $(, $($r:tt)*)?) => {{
        $p.suggest = ::core::option::Option::Some($crate::kit::choose::combo::offers($v));
        $crate::__go!(@go $cb Combo $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Stepper $p:ident $a:tt $b:tt $o:tt; enter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Stepper $p $a $b $o enter $v; $($($r)*)?) };
    (@go $cb:ident Stepper $p:ident $a:tt $b:tt $o:tt; limit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Stepper $p $a $b $o limit $v; $($($r)*)?) };
    (@go $cb:ident Stepper $p:ident $a:tt $b:tt $o:tt; onunit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Stepper $p $a $b $o onunit $v; $($($r)*)?) };
    (@go $cb:ident Stepper $p:ident $a:tt $b:tt $o:tt; settle : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Stepper $p $a $b $o settle $v; $($($r)*)?) };
    (@go $cb:ident Steppair $p:ident $a:tt $b:tt $o:tt; settle : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Steppair $p $a $b $o settle $v; $($($r)*)?) };
    (@go $cb:ident Stepgroup $p:ident $a:tt $b:tt $o:tt; settle : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Stepgroup $p $a $b $o settle $v; $($($r)*)?) };
    (@go $cb:ident Stepper $p:ident $a:tt $b:tt $o:tt; units : $v:expr $(, $($r:tt)*)?) => {{
        $p.units = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Stepper $p $a $b [menu]; $($($r)*)?)
    }};
    (@go $cb:ident Stepper $p:ident $a:tt $b:tt $o:tt; measure : $v:expr $(, $($r:tt)*)?) => {{
        $p.measure = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Stepper $p $a $b [menu]; $($($r)*)?)
    }};
    (@hear $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($crate::kit::entry::teller($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@go $cb:ident Field $p:ident $a:tt $b:tt $o:tt; stop : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@give $cb $p $a $b $o stop ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Field $p:ident $a:tt $b:tt $o:tt; valid :$v:expr $(, $($r:tt)*)?) => {{
        let __valid: State<bool> = $v;
        $crate::__go!(@give $cb $p $a $b $o valid (::std::rc::Rc::new(move |__ok: bool| __valid.set(__ok)) as $crate::kit::entry::Flag); $($($r)*)?)
    }};
    (@give $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident ($v:expr); $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($v);
        $crate::__go!(@go $cb Field $p $a $b [$($o)* $k]; $($r)*)
    }};
    (@go $cb:ident Field $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Field $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Field $p:ident $a:tt $b:tt [$($o:tt)*]; $w:ident $(, $($r:tt)*)?) => {{
        const _: () = $crate::must($crate::kit::Field::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::Field::<()>::WORDS);
        $crate::__go!(@go $cb Field $p $a $b [$($o)* ($w)]; $($($r)*)?)
    }};
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@seek $cb $p $a $b $o check ($crate::kit::entry::checker($v)); $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; valid : $v:expr $(, $($r:tt)*)?) => {{
        let __valid: State<bool> = $v;
        $crate::__go!(@seek $cb $p $a $b $o valid (::std::rc::Rc::new(move |__ok: bool| __valid.set(__ok)) as $crate::kit::entry::Flag); $($($r)*)?)
    }};
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; enter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o enter $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; settle : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o settle $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; onunit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o onunit $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; stop : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o stop $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o onpick $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; onfilter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o onfilter $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; onscope : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o onscope $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; onsort : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o onsort $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; onempty : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o onempty $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; all : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o all $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; ask : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o ask $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; image : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o image $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; scan : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb $p $a $b $o scan $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; filters : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@seek $cb $p $a $b $o filters ($crate::__sr_bag!($v)); $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; recents : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@seek $cb $p $a $b $o recents ($crate::__sr_bag!($v)); $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt [$($o:tt)*]; scopes : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Search $p $a $b [$($o)* units] scopes $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Search $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Search $p:ident $a:tt $b:tt [$($o:tt)*]; $w:ident $(, $($r:tt)*)?) => {{
        const _: () = $crate::must($crate::kit::Search::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::Search::<()>::WORDS);
        $crate::__go!(@go $cb Search $p $a $b [$($o)* ($w)]; $($($r)*)?)
    }};
    (@hear $cb:ident $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => { $crate::__go!(@seek $cb $p $a $b $o $k ($crate::kit::entry::teller($v)); $($r)*) };
    (@seek $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident ($v:expr); $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($v);
        $crate::__go!(@go $cb Search $p $a $b [$($o)* $k]; $($r)*)
    }};
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o check ($crate::kit::entry::checker($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; enter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o enter ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; settle : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o settle ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; stop : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o stop ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; pick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o pick ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; attach : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o attach ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; detach : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o detach ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; onmodel : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o onmodel ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; unreply : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hand $cb $p $a $b $o unreply ($crate::kit::entry::teller($v)); $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; valid : $v:expr $(, $($r:tt)*)?) => {{
        let __valid: State<bool> = $v;
        $crate::__go!(@hand $cb $p $a $b $o valid (::std::rc::Rc::new(move |__ok: bool| __valid.set(__ok)) as $crate::kit::entry::Flag); $($($r)*)?)
    }};
    (@hand $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident ($v:expr); $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($v);
        $crate::__go!(@go $cb Textbox $p $a $b [$($o)* $k]; $($r)*)
    }};
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Textbox $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Textbox $p:ident $a:tt $b:tt [$($o:tt)*]; $w:ident $(, $($r:tt)*)?) => {{
        const _: () = $crate::must($crate::kit::Textbox::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::Textbox::<()>::WORDS);
        $crate::__go!(@go $cb Textbox $p $a $b [$($o)* ($w)]; $($($r)*)?)
    }};
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Formset $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Formset $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Formset $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Check $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Check $p $a $b $o change (::core::option::Option::Some($crate::kit::tick::ticker($v))); $($($r)*)?) };
    (@go $cb:ident Check $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Check $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Check $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Check $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Check $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Check $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb CheckGroup $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; made : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb CheckGroup $p $a $b $o made (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; retry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb CheckGroup $p $a $b $o retry (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb CheckGroup $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb CheckGroup $p $a $b $o failed ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb CheckGroup $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident CheckGroup $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb CheckGroup $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Switch $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Switch $p $a $b $o change (::core::option::Option::Some($crate::kit::tick::ticker($v))); $($($r)*)?) };
    (@go $cb:ident Switch $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Switch $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Switch $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Switch $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Switch $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Switch $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Segment $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; retry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Segment $p $a $b $o retry (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Segment $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Segment $p $a $b $o failed ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Segment $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Segment $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Segment $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Slider $p $a $b $o change (::core::option::Option::Some($crate::kit::slide::told($v))); $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Slider $p $a $b $o done (::core::option::Option::Some($crate::kit::slide::told($v))); $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; show : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Slider $p $a $b $o show (::core::option::Option::Some($crate::kit::slide::shows($v))); $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Slider $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Slider $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Slider $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Slider $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Range $p $a $b $o change (::core::option::Option::Some($crate::kit::span::between($v))); $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Range $p $a $b $o done (::core::option::Option::Some($crate::kit::span::between($v))); $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; all : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Range $p $a $b $o all (::core::option::Option::Some($crate::kit::span::points($v))); $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; show : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Range $p $a $b $o show (::core::option::Option::Some($crate::kit::slide::shows($v))); $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Range $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Range $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Range $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Range $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stars $p $a $b $o change (::core::option::Option::Some($crate::kit::slide::told($v))); $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stars $p $a $b $o done (::core::option::Option::Some($crate::kit::slide::told($v))); $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; filter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stars $p $a $b $o filter (::core::option::Option::Some($crate::kit::slide::told($v))); $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; picked : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stars $p $a $b $o picked (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stars $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Stars $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Stars $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Stars $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o change (::core::option::Option::Some($crate::kit::drop::heard($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; all : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o all (::core::option::Option::Some($crate::kit::drop::heard($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o done (::core::option::Option::Some($crate::kit::drop::each($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o failed (::core::option::Option::Some($crate::kit::drop::each($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; refused : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o refused (::core::option::Option::Some($crate::kit::drop::each($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; removed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o removed (::core::option::Option::Some($crate::kit::drop::each($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o check (::core::option::Option::Some($crate::kit::drop::judge($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; address : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o address (::core::option::Option::Some($crate::kit::drop::address($v))); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Upload $p:ident $a:tt $b:tt $o:tt; lock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Upload $p $a $b $o lock ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; online $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Dot $p $a $b $o online; $($($r)*)?) };
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; clock $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Dot $p $a $b $o clock; $($($r)*)?) };
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; timer $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Dot $p $a $b $o timer; $($($r)*)?) };
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => {{
        $p.change = ::core::option::Option::Some($crate::kit::entry::teller($v));
        $crate::__go!(@go $cb Dot $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; saved : $v:expr $(, $($r:tt)*)?) => {{
        $p.saved = ::core::option::Option::Some($crate::kit::dot::saver($v));
        $crate::__go!(@go $cb Dot $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; label : $v:expr $(, $($r:tt)*)?) => {{
        $p.label = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Dot $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; status : $v:expr $(, $($r:tt)*)?) => {{
        $p.status = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Dot $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Dot $p:ident $a:tt $b:tt $o:tt; text : $v:expr $(, $($r:tt)*)?) => {{
        $p.text = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Dot $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Swatch $p:ident $a:tt $b:tt $o:tt; change : $v:expr$(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Swatch $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Swatch $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Swatch $p $a $b $o done (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Swatch $p:ident $a:tt $b:tt $o:tt; kept : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Swatch $p $a $b $o kept (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Swatch $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Swatch $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Swatch $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Swatch $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Swatch $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Swatch $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Swatch $p:ident $a:tt $b:tt $o:tt; lock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Swatch $p $a $b $o lock ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; added : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o added (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; removed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o removed (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; refused : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o refused (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; search : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o search (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; act : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o act (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o check (::core::option::Option::Some($crate::kit::tag::judge($v))); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Tags $p:ident $a:tt $b:tt $o:tt; lock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tags $p $a $b $o lock ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Clock $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Clock $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Clock $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Clock $p $a $b $o check (::core::option::Option::Some($crate::kit::tag::judge($v))); $($($r)*)?) };
    (@go $cb:ident Clock $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Clock $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Clock $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Clock $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Clock $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Clock $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Clock $p:ident $a:tt $b:tt $o:tt; lock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Clock $p $a $b $o lock ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; submit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb AuthCard $p $a $b $o submit (::core::option::Option::Some($crate::kit::auth::sender($v))); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb AuthCard $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; forget : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb AuthCard $p $a $b $o forget (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb AuthCard $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb AuthCard $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb AuthCard $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; note : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb AuthCard $p $a $b $o note ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb AuthCard $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb AuthCard $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident AuthCard $p:ident $a:tt $b:tt [$($o:tt)*]; $v:expr $(, $($r:tt)*)?) => {{
        $p.kids.push(::core::convert::Into::into($v));
        $crate::__go!(@go $cb AuthCard $p $a $b [$($o)* kid]; $($($r)*)?)
    }};
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; compared : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o compared (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; flexed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o flexed (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; picked : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o picked (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o check (::core::option::Option::Some($crate::kit::tag::judge($v))); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Stay $p:ident $a:tt $b:tt $o:tt; lock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Stay $p $a $b $o lock ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Daypick $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Daypick $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Daypick $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Daypick $p $a $b $o check (::core::option::Option::Some($crate::kit::tag::judge($v))); $($($r)*)?) };
    (@go $cb:ident Daypick $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Daypick $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Daypick $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Daypick $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Daypick $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Daypick $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Daypick $p:ident $a:tt $b:tt $o:tt; lock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Daypick $p $a $b $o lock ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; turned : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o turned (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; opened : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o opened (::core::option::Option::Some($crate::kit::cal::heard($v))); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; added : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o added (::core::option::Option::Some($crate::kit::cal::heard($v))); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; moved : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o moved (::core::option::Option::Some($crate::kit::cal::heard($v))); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; removed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o removed (::core::option::Option::Some($crate::kit::cal::heard($v))); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; saved : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o saved (::core::option::Option::Some($crate::kit::cal::saved($v))); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; plan : $v:expr $(, $($r:tt)*)?) => {{
        let __plan = $v;
        $p.events = ::core::option::Option::Some(::core::convert::Into::into(__plan.get()));
        $p.saved = ::core::option::Option::Some($crate::kit::cal::saved(move |__all| __plan.set(__all)));
        $crate::__go!(@go $cb Cal $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; warn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o warn ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Cal $p:ident $a:tt $b:tt $o:tt; lock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Cal $p $a $b $o lock ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Avatars $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Avatars $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Avatars $p:ident $a:tt $b:tt $o:tt; added : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Avatars $p $a $b $o added (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Avatars $p:ident $a:tt $b:tt $o:tt; removed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Avatars $p $a $b $o removed (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Avatars $p:ident $a:tt $b:tt $o:tt; onadd : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Avatars $p $a $b $o onadd (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Avatars $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Avatars $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Avatars $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Avatars $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; match : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb User $p $a $b $o fit $v; $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; size : $v:expr $(, $($r:tt)*)?) => {{
        $p.px = $crate::kit::face::Scale::scale($v, &mut $p.look).or($p.px);
        $crate::__go!(@go $cb User $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o change (::core::option::Option::Some($crate::kit::user::bell($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; onrole : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o onrole (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; onmute : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o onmute (::core::option::Option::Some($crate::kit::user::bell::<bool>($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; onblock : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o onblock (::core::option::Option::Some($crate::kit::user::bell::<bool>($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; onaccept : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o onaccept (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; ondecline : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o ondecline (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; onremove : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o onremove (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; onwave : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o onwave (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; onsave : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb User $p $a $b $o onsave (::core::option::Option::Some($crate::kit::user::saver($v))); $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb User $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident User $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb User $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Users $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Users $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Users $p:ident $a:tt $b:tt $o:tt; removed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Users $p $a $b $o removed (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Users $p:ident $a:tt $b:tt $o:tt; roled : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Users $p $a $b $o roled (::core::option::Option::Some($crate::kit::user::saver($v))); $($($r)*)?) };
    (@go $cb:ident Users $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Users $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Users $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Users $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Prose $p:ident $a:tt $b:tt [$($o:tt)*]; streaming : $v:expr $(, $($r:tt)*)?) => {{
        let __on: bool = ::core::convert::Into::into($v);
        if __on { $p.look.set_in("streaming", $crate::kit::Prose::<()>::WORDS); }
        $crate::__go!(@go $cb Prose $p $a $b [$($o)* (streaming)]; $($($r)*)?)
    }};
    (@go $cb:ident Prose $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Prose $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Prose $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Prose $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Heading $p:ident $a:tt $b:tt $o:tt; actions : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Heading $p $a $b $o actions ::std::vec![$(::core::convert::Into::<Node>::into($v)),*]; $($($r)*)?) };
    (@go $cb:ident Heading $p:ident $a:tt $b:tt $o:tt; actions : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Heading $p $a $b $o actions ::std::vec![::core::convert::Into::<Node>::into($v)]; $($($r)*)?) };
    (@go $cb:ident Heading $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Heading $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Heading $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Heading $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Quote $p:ident $a:tt $b:tt $o:tt; onlike : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Quote $p $a $b $o onlike (::core::option::Option::Some($crate::kit::tick::ticker($v))); $($($r)*)?) };
    (@go $cb:ident Quote $p:ident $a:tt $b:tt $o:tt; onsave : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Quote $p $a $b $o onsave (::core::option::Option::Some($crate::kit::tick::ticker($v))); $($($r)*)?) };
    (@go $cb:ident Quote $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Quote $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Quote $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Quote $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Divider $p:ident $a:tt $b:tt $o:tt; body : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Divider $p $a $b $o body (::core::option::Option::Some(::std::vec![$(::core::convert::Into::into($v)),*])); $($($r)*)?) };
    (@go $cb:ident Divider $p:ident $a:tt $b:tt $o:tt; body : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Divider $p $a $b $o body (::core::option::Option::Some(::std::vec![::core::convert::Into::into($v)])); $($($r)*)?) };
    (@go $cb:ident Divider $p:ident $a:tt $b:tt $o:tt; between : [$x:expr, $y:expr $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Divider $p $a $b $o between (::core::option::Option::Some(::std::vec![::core::convert::Into::into($x), ::core::convert::Into::into($y)])); $($($r)*)?) };
    (@go $cb:ident Divider $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Divider $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Divider $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Divider $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Feature $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Feature $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Feature $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Feature $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Features $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Features $p $a $b $o items $crate::kit::feature::set::Perks(::std::vec![$($crate::Perk::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Features $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Features $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Features $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Features $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Features $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Features $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; cols : [$($c:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o cols (::core::option::Option::Some($crate::kit::table::Cols(::std::vec![$($crate::TableColumn::from($c)),*]))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; rows : [$($v:tt)*] $(, $($r:tt)*)?) => {{
        $p.rows = ::core::option::Option::Some(::core::convert::Into::into([$($v)*]));
        $crate::__go!(@go $cb DataTable $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o change (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onremove : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onremove (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onorder : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onorder (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; picked : $v:expr $(, $($r:tt)*)?) => {{
        let __picked = $v;
        $crate::__go!(@keep $cb DataTable $p $a $b $o picked (::core::option::Option::Some($crate::kit::table::taken(move || __picked.get(), move |__new| __picked.set(__new)))); $($($r)*)?)
    }};
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; detail : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o detail (::core::option::Option::Some($crate::kit::table::shown($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; cell : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o cell (::core::option::Option::Some($crate::kit::table::drawn($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onedit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onedit (::core::option::Option::Some($crate::kit::table::edited($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onaction : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onaction (::core::option::Option::Some($crate::kit::table::worked($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onsort : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onsort (::core::option::Option::Some($crate::kit::table::ordered($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onpage : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onpage (::core::option::Option::Some($crate::kit::table::paged($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onsearch : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onsearch (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onfilter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onfilter (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onrow : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onrow (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; onadd : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o onadd (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; retry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o retry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb DataTable $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb DataTable $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident DataTable $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb DataTable $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Keys $p:ident $a:tt $b:tt $o:tt; rows : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Keys $p $a $b $o rows $crate::kit::keycap::KeyRows(::std::vec![$($crate::KeyRow::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Keys $p:ident $a:tt $b:tt $o:tt; onpress : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Keys $p $a $b $o onpress (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Keys $p:ident $a:tt $b:tt $o:tt; ondone : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Keys $p $a $b $o ondone (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Keys $p:ident $a:tt $b:tt $o:tt; onkey : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Keys $p $a $b $o onkey (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Keys $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Keys $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Keys $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Keys $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Kbdhelp $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Kbdhelp $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Kbdhelp $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; rows : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.rows = ::core::option::Option::Some($crate::kit::facts::FactRows(::std::vec![$($crate::kit::facts::FactTerm::from($v)),*]));
        $crate::__go!(@go $cb Facts $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; put : ($n:expr, $v:expr $(,)?) $(, $($r:tt)*)?) => {{
        $p.put.get_or_insert_with(::core::default::Default::default).hold($n, ::core::convert::Into::<Node>::into($v));
        $crate::__go!(@go $cb Facts $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Facts $p $a $b $o check (::core::option::Option::Some($crate::kit::facts::checks($v))); $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; onedit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Facts $p $a $b $o onedit (::core::option::Option::Some($crate::kit::facts::tells($v))); $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; onact : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Facts $p $a $b $o onact (::core::option::Option::Some($crate::kit::facts::tells($v))); $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; onsave : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Facts $p $a $b $o onsave (::core::option::Option::Some($crate::kit::facts::saves($v))); $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; onorder : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Facts $p $a $b $o onorder (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Facts $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Facts $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Facts $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Facts $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o items (::core::option::Option::Some($crate::kit::fault::ToFixes(::std::vec![$($crate::ToFix::from($v)),*]))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; form : [$(($l:expr, $i:expr, $f:expr $(,)?)),* $(,)?] $(, $($r:tt)*)?) => {{
        let mut __read = $crate::kit::fault::FormRead::default();
        $({
            let __field = &$f;
            __read.add($l, $i, __field.error(), __field.value());
        })*
        $p.form = ::core::option::Option::Some(__read.done());
        $crate::__go!(@go $cb Errors $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; at : $v:expr $(, $($r:tt)*)?) => {{
        let __at = $v;
        $crate::__go!(@keep $cb Errors $p $a $b $o at (::core::option::Option::Some($crate::kit::fault::spot(__at.get(), move |__to| {
            if let ::core::option::Option::Some(__to) = $crate::kit::fault::FaultSpot::from_spot(&__to) {
                __at.set(__to);
            }
        }))); $($($r)*)?)
    }};
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; onclear : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o onclear (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; onsend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o onsend (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; onjump : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o onjump (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; onfix : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o onfix (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; onskip : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o onskip (::core::option::Option::Some($crate::kit::list::flips($v))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; onkeep : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Errors $p $a $b $o onkeep (::core::option::Option::Some($crate::kit::facts::tells($v))); $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Errors $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Errors $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Errors $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Snippet $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Snippet $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Snippet $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; lanes : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.lanes = ::core::option::Option::Some($crate::kit::kanban::KanbanLanes(::std::vec![$(<$crate::KanbanLane as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Kanban $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; cards : $v:expr $(, $($r:tt)*)?) => {{
        $p.cards = ::core::option::Option::Some($crate::__kanban_given!($v));
        $crate::__go!(@go $cb Kanban $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; put : ($n:expr, $v:expr $(,)?) $(, $($r:tt)*)?) => {{
        $p.put.get_or_insert_with(::core::default::Default::default).hold($n, ::core::convert::Into::<Node>::into($v));
        $crate::__go!(@go $cb Kanban $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; actions : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Kanban $p $a $b $o actions $crate::kit::list::RowActs(::std::vec![$(<$crate::RowAct as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; group $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Kanban $p $a $b $o group; $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; sort $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Kanban $p $a $b $o sort; $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; loading $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Kanban $p $a $b $o loading; $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; readonly $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Kanban $p $a $b $o readonly; $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o check (::core::option::Option::Some($crate::kit::kanban::judge($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; detail : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o detail (::core::option::Option::Some($crate::kit::kanban::inside($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onmove : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onmove (::core::option::Option::Some($crate::kit::kanban::mover($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onadd : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onadd (::core::option::Option::Some($crate::kit::kanban::carder($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onedit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onedit (::core::option::Option::Some($crate::kit::kanban::carder($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; ondelete : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o ondelete (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onarchive : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onarchive (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onchoose : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onchoose (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onopen (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onlane : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onlane (::core::option::Option::Some($crate::kit::kanban::laner($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onaction : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onaction (::core::option::Option::Some($crate::kit::kanban::worker($v))); $($($r)*)?) };
    (@go $cb:ident Kanban $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Kanban $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        let __items: ::std::vec::Vec<$crate::Twig> = ::std::vec![$($crate::Twig::from($v)),*];
        $crate::__go!(@keep $cb Tree $p $a $b $o items (::core::option::Option::Some($crate::TreeData::from(__items))); $($($r)*)?)
    }};
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; put : ($n:expr, $v:expr $(,)?) $(, $($r:tt)*)?) => {{
        $p.put.get_or_insert_with(::core::default::Default::default).hold($n, ::core::convert::Into::<Node>::into($v));
        $crate::__go!(@go $cb Tree $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; data : $v:expr $(, $($r:tt)*)?) => {{
        let __data = $v;
        $crate::__go!(@keep $cb Tree $p $a $b $o data (::core::option::Option::Some($crate::kit::tree::both(move || __data.get(), move |__new| __data.set(__new)))); $($($r)*)?)
    }};
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; checked : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@pick $cb Tree $p $a $b $o checked $v; $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; opened : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@pick $cb Tree $p $a $b $o opened $v; $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; find : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@pick $cb Tree $p $a $b $o find $v; $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o check (::core::option::Option::Some($crate::kit::tree::judge($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; preview : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o preview (::core::option::Option::Some($crate::kit::tree::preview($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onselect : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onselect (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; oncheck : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o oncheck (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; ondelete : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o ondelete (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onopen (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onmove : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onmove (::core::option::Option::Some($crate::kit::tree::mover($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onrename : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onrename (::core::option::Option::Some($crate::kit::facts::tells($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onadd : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onadd (::core::option::Option::Some($crate::kit::facts::tells($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onchange : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onchange (::core::option::Option::Some($crate::kit::tree::changer($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onaction : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onaction (::core::option::Option::Some($crate::kit::table::worked($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Tree $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tree $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Tree $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Tree $p $a $b $o $w; $($($r)*)?) };
    (@pick $cb:ident Tree $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => {{
        let __bound = $v;
        $crate::__go!(@keep $cb Tree $p $a $b $o $k (::core::option::Option::Some($crate::kit::table::taken(move || $crate::kit::tree::TreePick::read(&__bound.get()), move |__new| __bound.set($crate::kit::tree::TreePick::write(__new))))); $($r)*)
    }};
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.items = ::core::option::Option::Some($crate::__listing_rows!($($v),*));
        $crate::__go!(@go $cb Listing $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; items : $v:expr $(, $($r:tt)*)?) => {{
        $p.items = ::core::option::Option::Some($crate::__listing_given!($v));
        $crate::__go!(@go $cb Listing $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; put : ($n:expr, $v:expr $(,)?) $(, $($r:tt)*)?) => {{
        $p.put.get_or_insert_with(::core::default::Default::default).hold($n, ::core::convert::Into::<Node>::into($v));
        $crate::__go!(@go $cb Listing $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; picked : $v:expr $(, $($r:tt)*)?) => {{
        let __picked = $v;
        $crate::__go!(@keep $cb Listing $p $a $b $o picked (::core::option::Option::Some($crate::kit::list::picks(move || __picked.get(), move |__new| __picked.set(__new)))); $($($r)*)?)
    }};
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; left : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Listing $p $a $b $o left $crate::kit::list::RowActs(::std::vec![$(<$crate::RowAct as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; right : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Listing $p $a $b $o right $crate::kit::list::RowActs(::std::vec![$(<$crate::RowAct as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; menu : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Listing $p $a $b $o menu $crate::kit::list::RowActs(::std::vec![$(<$crate::RowAct as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; bulk : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Listing $p $a $b $o bulk $crate::kit::list::RowActs(::std::vec![$(<$crate::RowAct as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o change (::core::option::Option::Some($crate::kit::list::told($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onadd : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onadd (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onopen (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onsearch : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onsearch (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onedit : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onedit (::core::option::Option::Some($crate::kit::list::tells($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onact : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onact (::core::option::Option::Some($crate::kit::list::tells($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; ondelete : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o ondelete (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onpick (::core::option::Option::Some($crate::kit::many::lister($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onmove : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onmove (::core::option::Option::Some($crate::kit::list::moved($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; ontick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o ontick (::core::option::Option::Some($crate::kit::list::flips($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onswitch : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onswitch (::core::option::Option::Some($crate::kit::list::flips($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onmore : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onmore (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; error : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Listing $p $a $b $o error ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Listing $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Listing $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Listing $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pager $p $a $b $o items $crate::kit::pager::item::PageItems(::std::vec![$(<$crate::PageItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; bind_size : $v:expr $(, $($r:tt)*)?) => {{
        let __size = $v;
        $crate::__go!(@keep $cb Pager $p $a $b $o tie (::core::option::Option::Some($crate::kit::pager::tied(__size.get(), move |__new| __size.set(__new)))); $($($r)*)?)
    }};
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; before : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o before ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; after : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o after ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o failed ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o change (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; onsize : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o onsize (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; onturn : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o onturn (::core::option::Option::Some($crate::kit::sect::bell($v))); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; onmore : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o onmore (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Pager $p $a $b $o onretry (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Pager $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Pager $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Pager $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toc $p $a $b $o items $crate::kit::toc::TocItems(::std::vec![$(<$crate::TocItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; markdown : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toc $p $a $b $o items $crate::kit::toc::TocItems::markdown($v); $($($r)*)?) };
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; from : $v:expr $(, $($r:tt)*)?) => {{
        let mut __outline = $crate::kit::prose::Outline::default();
        let (__story, __marks): (&mut Node, bool) = ($v, false);
        $crate::__name_heads!(::core::slice::from_mut(__story), __outline, __marks);
        $crate::__go!(@note $cb Toc $p $a $b $o items $crate::kit::toc::TocItems::heads(__outline.heads); $($($r)*)?)
    }};
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; onpart : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toc $p $a $b $o onpart $crate::kit::sect::bell($v); $($($r)*)?) };
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; onread : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toc $p $a $b $o onread $crate::kit::sect::bell($v); $($($r)*)?) };
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toc $p $a $b $o onpick $crate::kit::sect::bell($v); $($($r)*)?) };
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Toc $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Toc $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Toc $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; ontime : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o ontime (::core::option::Option::Some($crate::kit::film::tells($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onseek : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onseek (::core::option::Option::Some($crate::kit::film::tells($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onspeed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onspeed (::core::option::Option::Some($crate::kit::film::tells($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onvolume : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onvolume (::core::option::Option::Some($crate::kit::film::tells($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onnext : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onnext (::core::option::Option::Some($crate::kit::film::picks($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onchapter : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onchapter (::core::option::Option::Some($crate::kit::film::chapters($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onanswer : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onanswer (::core::option::Option::Some($crate::kit::film::answers($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onlike : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onlike (::core::option::Option::Some($crate::kit::tick::ticker($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; onfail : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Player $p $a $b $o onfail (::core::option::Option::Some($crate::kit::sect::runner($v))); $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; at : $v:expr $(, $($r:tt)*)?) => {{
        let __placed = $v;
        $crate::__go!(@keep $cb Player $p $a $b $o at (::core::option::Option::Some($crate::kit::film::tie(move || __placed.get(), move |__new| __placed.set(__new)))); $($($r)*)?)
    }};
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Player $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Player $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Player $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Banner $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Banner $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Banner $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Ctxmenu $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Ctxmenu $p $a $b $o items $crate::kit::ctx::CtxItems(::std::vec![$(<$crate::CtxItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Ctxmenu $p:ident $a:tt $b:tt $o:tt; quick : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Ctxmenu $p $a $b $o quick $crate::kit::ctx::CtxItems(::std::vec![$(<$crate::CtxItem as ::core::convert::From<_>>::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Ctxmenu $p:ident $a:tt $b:tt $o:tt; onopen : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Ctxmenu $p $a $b $o onopen (::core::option::Option::Some($crate::kit::ctx::opens($v))); $($($r)*)?) };
    (@go $cb:ident Ctxmenu $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Ctxmenu $p $a $b $o onpick (::core::option::Option::Some($crate::kit::ctx::picks($v))); $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Lightbox $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Lightbox $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Lightbox $p:ident $a:tt $b:tt [$($o:tt)*]; $v:expr $(, $($r:tt)*)?) => {{
        $p.kids.push(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Lightbox $p $a $b [$($o)* kids]; $($($r)*)?)
    }};
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Gallery $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Gallery $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Gallery $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; files : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o files $crate::kit::block::CodeFiles(::std::vec![$($crate::CodeFile::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; steps : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o steps $crate::kit::block::CodeFiles(::std::vec![$($crate::CodeFile::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; beside : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o beside $crate::kit::block::CodeFiles(::std::vec![$($crate::CodeFile::from($v)),*]); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; note : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o note $crate::kit::block::noted(::std::vec![$($crate::kit::block::Noted::noted($v)),*]); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; call : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o call $crate::kit::block::noted(::std::vec![$($crate::kit::block::Noted::noted($v)),*]); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; tips : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o tips $crate::kit::block::noted(::std::vec![$($crate::kit::block::Noted::noted($v)),*]); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; words : $v:literal $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o words [$v]; $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Codeblock $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; onrun : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Codeblock $p $a $b $o onrun (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; output : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Codeblock $p $a $b $o output ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; took : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Codeblock $p $a $b $o took ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Codeblock $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Codeblock $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Codeblock $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; done : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o done $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; copy : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o copy $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; title : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o title $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; icon : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o icon $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; kind : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o kind $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; image : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o image $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; video : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o video $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; avatar : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o avatar $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; status : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o status $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; link : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o link $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; foot : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o foot $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; steps : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o steps $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; code : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o code $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; colors : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o colors $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; rating : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o rating $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; progress : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o progress $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; value : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o value $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; trend : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o trend $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; chart : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o chart $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; rows : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o rows $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; more : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o more $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; timer : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tip $p $a $b $o timer $v; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; typed $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Tip $p $a $b $o typed; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; cut $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Tip $p $a $b $o cut; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; follow $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Tip $p $a $b $o follow; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; follow_x $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Tip $p $a $b $o follow_x; $($($r)*)?) };
    (@go $cb:ident Tip $p:ident $a:tt $b:tt $o:tt; follow_y $(, $($r:tt)*)?) => { $crate::__go!(@mark $cb Tip $p $a $b $o follow_y; $($($r)*)?) };
    (@go $cb:ident Skiplink $p:ident $a:tt $b:tt $o:tt; items : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => {{
        $p.items = ::core::option::Option::Some($crate::SkipItems(::std::vec![$(<$crate::SkipItem as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb Skiplink $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Skiplink $p:ident $a:tt $b:tt $o:tt; hotkey : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Skiplink $p $a $b $o hotkey $v; $($($r)*)?) };
    (@go $cb:ident Skiplink $p:ident $a:tt $b:tt $o:tt; onskip : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Skiplink $p $a $b $o onskip (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Radios $p $a $b $o change (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; made : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Radios $p $a $b $o made (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; retry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Radios $p $a $b $o retry (::core::option::Option::Some($crate::kit::entry::teller($v))); $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Radios $p $a $b $o good ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@keep $cb Radios $p $a $b $o failed ($crate::Maybe::maybe($v)); $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Radios $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Radios $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Radios $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Tabs $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tabs $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Tabs $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Tabs $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Tabbar $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Tabbar $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Tabbar $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Tabbar $p $a $b $o $w; $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@note $cb Drawer $p $a $b $o $k $v; $($($r)*)?) };
    (@go $cb:ident Drawer $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__go!(@word_in $cb Drawer $p $a $b $o $w; $($($r)*)?) };
    (@keep $cb:ident $P:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident ($v:expr); $($r:tt)*) => {{
        $p.$k = $v;
        $crate::__go!(@go $cb $P $p $a $b [$($o)* $k]; $($r)*)
    }};
    (@word_in $cb:ident $P:ident $p:ident $a:tt $b:tt [$($o:tt)*] $w:ident; $($r:tt)*) => {{
        const _: () = $crate::must($crate::kit::$P::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::$P::<()>::WORDS);
        $crate::__go!(@go $cb $P $p $a $b [$($o)* ($w)]; $($r)*)
    }};
    (@note $cb:ident $P:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident $v:expr; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb $P $p $a $b [$($o)* $k]; $($r)*)
    }};
    (@mark $cb:ident $P:ident $p:ident $a:tt $b:tt [$($o:tt)*] $w:ident; $($r:tt)*) => {{
        const _: () = $crate::must($crate::kit::$P::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::$P::<()>::WORDS);
        $crate::__go!(@go $cb $P $p $a $b [$($o)* $w]; $($r)*)
    }};
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; change : $v:expr $(, $($r:tt)*)?) => {{
        $p.change = ::core::option::Option::Some($crate::kit::many::lister($v));
        $crate::__go!(@go $cb Multiselect $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; failed : $v:expr $(, $($r:tt)*)?) => {{
        $p.failed = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Multiselect $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; good : $v:expr $(, $($r:tt)*)?) => {{
        $p.good = $crate::Maybe::maybe($v);
        $crate::__go!(@go $cb Multiselect $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; made : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Multiselect $p $a $b $o made $v; $($($r)*)?) };
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; search : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Multiselect $p $a $b $o search $v; $($($r)*)?) };
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; more : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Multiselect $p $a $b $o more $v; $($($r)*)?) };
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; retry : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Multiselect $p $a $b $o retry $v; $($($r)*)?) };
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; act : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Multiselect $p $a $b $o act $v; $($($r)*)?) };
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; opened : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Multiselect $p $a $b $o opened $v; $($($r)*)?) };
    (@go $cb:ident Multiselect $p:ident $a:tt $b:tt $o:tt; closed : $v:expr $(, $($r:tt)*)?) => { $crate::__go!(@hear $cb Multiselect $p $a $b $o closed $v; $($($r)*)?) };
    (@go $cb:ident Empty $p:ident $a:tt $b:tt $o:tt; $($r:tt)+) => { $crate::__scenes!($cb Empty $p $a $b $o; $($r)+) };
    (@go $cb:ident Status $p:ident $a:tt $b:tt $o:tt; $($r:tt)+) => { $crate::__scenes!($cb Status $p $a $b $o; $($r)+) };
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => {{
        $p.$k =::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => {{
        const _: () = $crate::must($crate::kit::$P::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::$P::<()>::WORDS);
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@go $cb:ident Toaster $p:ident $a:tt $b:tt $o:tt; $v:expr $(, $($r:tt)*)?) => {{
        $p.kids.push(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Toaster $p $a $b [kid]; $($($r)*)?)
    }};
    (@go $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; $v:expr $(, $($r:tt)*)?) => {{
        $p.kids.push(::core::convert::Into::into($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    (@ev $cb:ident $P:ident $p:ident [$($a:tt)*] $b:tt $o:tt [$($c:tt)*]; , $($r:tt)*) => {
        $crate::__go!(@go $cb $P $p [$($a)* $($c)* ,] $b $o; $($r)*)
    };
    (@ev $cb:ident $P:ident $p:ident [$($a:tt)*] $b:tt $o:tt [$($c:tt)*];) => {
        $crate::__go!(@go $cb $P $p [$($a)* $($c)* ,] $b $o;)
    };
    (@ev $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt [$($c:tt)*]; $t:tt $($r:tt)*) => {
        $crate::__go!(@ev $cb $P $p $a $b $o [$($c)* $t]; $($r)*)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __vis {
    ($v:expr) => {
        match $v {
            $crate::Visual::Svg(svg) => markup(svg),
            $crate::Visual::Text(text) => Node::from(text),
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __icon {
    ($v:expr, $class:expr) => {
        ::core::option::Option::map($v, |visual: $crate::Visual| span![class: $class, aria-hidden: "true", $crate::__vis!(visual)])
    };
}

macro_rules! props {
    ($(#[$m:meta])* $name:ident [$($word:literal),* $(,)?] { $($(#[$fm:meta])* $field:ident : $ty:ty),* $(,)? }) => {
        $(#[$m])*
        pub struct $name<N> {
            pub look: $crate::Look,
            pub kids: ::std::vec::Vec<N>,
            $($(#[$fm])* pub $field: ::core::option::Option<$ty>,)*
        }
        impl<N> ::core::default::Default for $name<N> {
            fn default() -> Self {
                Self { look: ::core::default::Default::default(), kids: ::std::vec::Vec::new(), $($field: ::core::option::Option::None,)* }
            }
        }
        impl<N> $name<N> {
            pub const WORDS: &'static [&'static str] = &[$($word),*];
        }
    };
    ($name:ident [$($word:literal),* $(,)?] { $($field:ident : $ty:ty),* $(,)? } over $base:ident) => {
        pub struct $name<N> {
            pub look: $crate::Look,
            pub kids: ::std::vec::Vec<N>,
            pub base: $base<N>,
            $(pub $field: ::core::option::Option<$ty>,)*
        }
        impl<N> ::core::default::Default for $name<N> {
            fn default() -> Self {
                Self { look: ::core::default::Default::default(), kids: ::std::vec::Vec::new(), base: ::core::default::Default::default(), $($field: ::core::option::Option::None,)* }
            }
        }
        impl<N> $name<N> {
            pub const WORDS: &'static [&'static str] = {
                const OWN: &[&str] = &[$($word),*];
                const ALL: [&str; OWN.len() + $base::<()>::WORDS.len()] = $crate::look::both(OWN, $base::<()>::WORDS);
                &ALL
            };
        }
        impl<N> ::core::ops::Deref for $name<N> {
            type Target = $base<N>;
            fn deref(&self) -> &$base<N> {
                &self.base
            }
        }
        impl<N> ::core::ops::DerefMut for $name<N> {
            fn deref_mut(&mut self) -> &mut $base<N> {
                &mut self.base
            }
        }
    };
}
