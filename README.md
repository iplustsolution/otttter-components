<div align="center">

<h1>otttter-components</h1>

<p><b>154 beautiful, working UI components for <a href="https://otttter.com/">otttter</a> apps. One short macro each.</b><br>
Buttons, forms, custom selects and date pickers, dialogs, menus, tables, page sections, shop blocks, app shells and charts that work in the browser, look right in light and
dark mode, and fit every screen from a 320px phone to 4K.</p>

<p>
  <img alt="A package for otttter" src="https://img.shields.io/badge/package%20for-otttter-FF8000?style=for-the-badge">
  <img alt="154 components" src="https://img.shields.io/badge/components-154-FF8000?style=for-the-badge">
  <img alt="One dependency: otttter-icon" src="https://img.shields.io/badge/dependencies-otttter--icon%20only-FF8000?style=for-the-badge">
</p>

<p><a href="https://otttter.com/package/otttter-components"><b>Live examples and every setting</b></a></p>

</div>

## Install

```sh
otttter install otttter-components
```

or add `otttter-components = "0.1"` to `[dependencies]`.

## Use

```rust
use otttter_components::*;

pub fn page() -> Node {
    let name = state(String::new());
    let count = state(0);
    div![
        field!("Your name", bind: name, clear),
        btn!("Add one", primary, onclick: move || count.up()),
        p!["Hello ", name, ", you clicked ", count, " times"],
    ]
}
```

Everything after the first argument is optional and can come in any order:

```rust
btn!("Save")
btn!("Delete", danger, outline, pill, onclick: move || remove())
btn!("Next", primary, gradient, end: icons::arrow_right())
password!("Password", bind: secret)
modal!("Delete project?", trigger: btn!("Delete", danger), text: "This cannot be undone.", yes: "Delete")
tabs!(labels: ["Overview", "Settings"], {overview}, {settings})
```

## Three kinds of argument

| You write | What it is |
| :--- | :--- |
| a bare word: `primary`, `outline`, `lg`, `pill`, `full` | A style. An unknown word stops the build with a clear message. |
| `name: value`: `icon: icons::mail()`, `bind: email`, `max: 10` | A setting. |
| `on<event>: move \|\| …`: `onclick`, `oninput`, `onchange`, `onkeydown`… | An event, exactly as on a tag. |

The words every component knows:

| | Words |
| :--- | :--- |
| Color | `primary` `secondary` `success` `warning` `danger` `info`, or any Tailwind hue (`pink`, `sky`, `emerald`…); `color: value` at run time |
| Look | `solid` `soft` `outline` `ghost` `link` `gradient` `glow` `glass` `raised` `dashed` `shadow`; `look: value` |
| Size | `xs` `sm` `md` `lg` `xl`; `size: value` |
| Corners | `square` `rounded` `pill`; `radius: "none" \| "sm" \| "md" \| "lg" \| "xl" \| "full"` |

## Your classes win

```rust
btn!("Save", class: "bg-black px-10 text-white")
field!("Email", label_class: "text-red-600", input_class: "font-mono")
```

Where your classes set the same thing as the component (a background, a padding, a text color…), yours replace the
component's. Everything else stays. Most components also take a setting per part, such as `label_class`,
`panel_class` or `item_class`.

## Buttons that do more

```rust
btn!("Buy", gradient, violet, ripple, spotlight, tilt, magnetic, burst)
btn!("Delete", danger, hold: 1.5, onclick: move || remove())
btn!("Archive", undo: 5, onclick: move || archive())
btn!("Send code", cooldown: 30, onclick: move || send())
btn!("Upload", progress: 40)
btn!("Copy link", copy: "https://otttter.com")
btn!("Search", hotkey: "mod+k", onclick: move || open())
iconbtn!(theme: "toggle")
iconbtn!(icons::play(), label: "Play", swap: icons::pause(), bind: playing)
iconbtn!(icons::settings(), label: "Settings", motion: "spin")
```

| | Words and settings of `btn!` and `iconbtn!` |
| :--- | :--- |
| Follow the pointer | `ripple` `spotlight` `tilt` `magnetic` `burst` |
| Move | `beam` `aurora` `neon` `shimmer` `pulse` `roll` `shine` `lift` `liquid` `sparkle` `jelly` `glitch` `appear` |
| Icon | `motion: "spin"` (`bounce` `shake` `swing` `beat` `pop` `float` `flip` `nudge` `tada` `launch` `draw`) `always` `swap:` `fill` `ring` |
| Theme | `theme: "toggle"` (`"cycle"` `"light"` `"dark"` `"system"`) `reveal: "circle"` (`"wipe"` `"fade"` `"none"`) |
| Content | `sub:` `picture:` `badge:` `dot` `tip:` `keys:` `stacked` `expand` `wrap` `start` |
| Fit | `full` `phone_full` `touch` |
| Safety | `hold: 1.5` `confirm: "Sure?"` `undo: 5` `no_double` |
| Time | `cooldown: 30` `auto: 10` `once` `repeat` |
| Result | `loading:` `progress:` `done:` `done_text:` `failed:` `failed_text:` |
| Jobs | `bind:` `copy:` `share:` `say:` `hotkey:` `download:` `haptic` `sound` `online` |

Groups move too: `btns!(btn!("Day", ghost), btn!("Week", ghost), glide, bind: chosen)` slides a highlight to the chosen
button. `chosen` is a `State` of a `usize` for one choice, an `Option<usize>` for one or none, or a `Vec<usize>` for several.

| | Words and settings of `btns!` |
| :--- | :--- |
| Highlight | `glide` with `highlight: "solid"` (`"soft"` `"gradient"` `"glow"` `"aurora"` `"line"` `"ring"`) and any color word |
| Frame | `tray` `glass` `gradient` `glow` `raised` `shadow` `outline` `dashed` `ghost` |
| Move | `dock` `grow` `dim` `appear` `speed: 0.6` |
| Fit | `gap: 8` `columns: 3` `more: 3` `compact` `phone_stack` `scroll` `divided` |
| Choose (with `bind:`) | arrow keys, `keys: "alt"` `swipe` `auto: 4` `remember: "name"` |
| Other | `disabled` `label:` |

The effects are CSS that comes with the button, so they need no WebAssembly and stand still for people who ask for less
motion. A plain button carries none of it. What waits, counts or remembers (`hold:`, `confirm:`, `undo:`, `cooldown:`,
`auto:`, `once`, `repeat`, `no_double`, `haptic`, `sound`, `online`, `bind:`, `copy:`, `share:`, `say:`, `hotkey:`, `theme:`) keeps
state, so like `state()` it cannot sit inside an `if` or a loop. In a form, `submit` works with `hold:` and `confirm:`, but not with
`undo:` or `auto:`.

## Links that do more

```rust
linkto!("Pricing", "/pricing", slide, arrow)
linkto!("Guide", "/docs", preview: "The guide", preview_text: "Ten short steps")
linkto!("Components", "/ui", card, spotlight, sub: "Ready parts", icon: icons::package())
linkto!("Email us", email: "hello@example.com", subject: "Hello")
linkto!("crates.io", "https://crates.io", external, leave: "You are leaving for crates.io.")
```

| | Words and settings of `linkto!` |
| :--- | :--- |
| Line | `underline` `plain` `grow` `slide` `center` `double` `rise` `marker` `sweep` `wavy` `dashes` `dots` `sketch` `brackets` |
| Text | `rainbow` `sheen` `halo` `roll` `bolder` `lift` `pop` `appear` `dim` |
| Tune | `speed: 0.6` `thick: 3` `colorful` `always` |
| Look | any look word makes a chip, `card` a box; `ripple` `spotlight` `tilt` `magnetic` `beam` `glint` `sparkle` |
| Arrow | `arrow` `back` `external` `fly` |
| Content | `icon:` `end:` `motion:` `sub:` `picture:` `badge:` `dot` `keys:` `tip:` `preview:` `preview_text:` `preview_picture:` |
| Address | `email:` `phone:` `sms:` `whatsapp:` `map:` with `subject:` `message:` |
| Jobs | `copy:` `share:` `leave:` `hotkey:` `auto: 5` `download:` |
| Place | `stretch` `skip` `smooth` `full` `current` `visited` `disabled` `newtab` `target:` `rel:` |

The styles are CSS that comes with the link, and a plain link carries none of it. The link to the page you are on keeps
its line. Until the page is awake, a link with `leave:` or `auto:` simply opens. `copy:`, `share:`, `leave:`, `hotkey:` and
`auto:` keep state, so they cannot sit inside an `if` or a loop.

## Floating buttons that do more

```rust
fab!(label: "Create", fabitem!("Post", icon: icons::pencil()), fabitem!("Photo", icon: icons::image()))
fab!(label: "Share", arc, icon: icons::share(), fabitem!("Mail", icon: icons::mail()), fabitem!("Link", icon: icons::link()))
fab!("Chat", icon: icons::message_circle(), heading: "Talk to us", div![p!["We answer fast."], close!("Done")])
fab!("Back to top", icon: icons::arrow_up(), href: "#", on_scroll, hide_end, shrink)
fab!(label: "Help", drag, bubble: "Need a hand?")
```

| | Words and settings of `fab!` |
| :--- | :--- |
| Menu | `fabitem!` actions in a column, `row`, `arc` or `panel`; `dim` `spread: 110` |
| Panel | any other content, with `heading:` `panel_class:` |
| Place | `left` `right` `center` `top` `bottom` `middle` `edge` `inline` `offset: 40` `raise: 64` `drag` |
| Scroll and screen | `on_scroll` `hide_end` `shrink` `compact` `phone_only` `desktop_only` |
| Shape and motion | `morph` `blob` `float` `wiggle` `expand` `lift` and every effect of `btn!` |
| News | `badge:` `dot` `progress:` `tip:` `bubble:` |
| Jobs | `hold:` `confirm:` `undo:` `cooldown:` `auto:` `copy:` `share:` `say:` `hotkey:` `theme:` as in `btn!` |

Menus and panels are the browser's own popover, so they open in a layout and before the page is awake. Two menus with the
same label and words on one page need an `id:` each. `drag` and the jobs keep state, so they cannot sit inside an `if` or a loop.

## Text fields

```rust
field!("Work email", float, rules: ["email"], good: "Looks good", tick, domains, complete)
field!("Newsletter", rules: ["email"], button: "Join", empties, enter: move |text| save(text))
field!("Price", money, bind: price, prefix: "$", units: ["USD", "EUR"], unit: "USD")
field!("Card number", mask: "card", guide, rules: ["card"])
field!("New password", eye, generate, meter, checklist, rules: ["min 8", "upper", "digit"])
field!("City", suggest: ["Paris", "Porto", "Prague"], complete, glow, violet)
field!("Ask", prompt, orbit, send, voice, emoji, commands: [("summarize", "Make it short")], enter: move |text| ask(text))
field!("Phone", phone, country: "IN", bind: phone)
field!("Price", money, units: [("🇺🇸", "USD", "US Dollar"), ("🇪🇺", "EUR", "Euro")])
field!("Skills", chips, max: 5, counter, bind: skills)
```

| | Words and settings |
| :--- | :--- |
| Label | `float` `notch` `inset` `beside` `hide_label` `corner:` `optional` `tip:` |
| Inside the box | `icon:` `end:` `prefix:` `suffix:` `picture:` `units:` `unit:` `onunit:` `units_first` `keys:` |
| Buttons inside | `button:` `button_icon:` `send` `joined` `clear` `copy` `paste` `voice` `undo` `lock` `eye` `generate` `steps` |
| Sending and events | `enter: \|text\| …` `empties` `settle: \|text\| …` `wait: 500` `valid: state` |
| Checks | `rules: ["email", "min 8: Make it longer"]` `check: \|text\| …` `from:` `to:` `live` `good:` `warn:` `tick` |
| Shaping the text | `mask:` `guide` `bare` `money` `grouped` `decimals:` `step:` `upper` `lower` `titled` `trim` `digits` `letters` `no_spaces` `slug` `only:` |
| Help while typing | `suggest:` `complete` `domains` `recent:` `placeholders:` `counter` `counter_ring` `counter_bar` `soft_max` `meter` `checklist` |
| Memory and keys | `remember:` `hotkey:` `select_all` `keyboard:` `enter_key:` `language:` `haptic` `sound` |
| Animation | `glow` `neon` `beam` `aurora` `trace` `liquid` `sweep` `corners` `scan` `pulse` `lift` `appear` `expand` `motion: "pop"` |
| Looks | `holo` `cyber` `clay` `crystal` `orbit` `terminal` `raised` `edit` `big` `mono` `center`, and every style, color, size and corner |
| Whole kinds of input | `prompt` (many lines, tools below) `phone` `country:` `chips` `palette` `emoji` `math` `slider` |
| Lists | `units:` `suggest:` `mentions:` `commands:` take texts, `(icon, name, note)` or `(icon, name, note, group)`. `empty:` is shown when nothing fits |
| Progress | `status: "saving"` `"saved"` `"failed"` or your own word, `progress: 40`, `stop: \|text\| …` turns the send button into a stop button while `loading:` is true |

`password!` and `searchbox!` take all of them too. With these settings a field keeps state, so it cannot sit inside an `if` or a loop. A plain `field!` stays as light as before.

## Passwords

`password!("Password")` is a small field with a lock and an eye. Each word adds one thing:

```rust
password!("Create a password", new, vault, generator, confirm, meter, checklist: "grid",
    rules: ["min 12", "not_common", "not_personal", "good"], personal: [name, email], valid: ready, enter: move |text| save(text))
password!("Your password", forgot: "/reset", passkey: move |name| sign_in(name), tries: left, locked: seconds, onunlock: move |_| free())
password!("API key", copy_for: 20, reveal: "hold", effect: "blur", bind: key)
password!("Card PIN", pin, max: 4)
```

| | Words and settings |
| :--- | :--- |
| Strength | `meter` or `meter: "segments"` `"bar"` `"ring"` `"glow"` `"words"`, `onstrength: \|name\| …`, `personal: [..]` |
| Rules | `checklist` or `checklist: "list"` `"grid"` `"chips"` `"panel"`, `rules:` also takes `not_common` `not_personal` `no_repeats` `no_runs` `words 4` `good` `strong`, and `rule: ("Has a star", \|text: &str\| text.contains('*'))` adds your own |
| Second field | `confirm` `confirm: "Type it again"` `no_paste` (only for this field) |
| Making one | `generator` (a panel) `generate` (one click) `length: 24` `symbols: "-_."` |
| Kinds | `new` `pin` `passphrase` |
| Showing | `reveal: "hold"` `reveal_for: 5` `last_letter` `effect: "blur"` `"scramble"` `"wipe"` `"none"` |
| Copy and paste | `copy_for: 20` `paste_note` |
| Signing in | `username:` `forgot:` `forgot_text:` `passkey: \|username\| …` `passkey_text:` `tries:` `locked:` `onunlock:` `unlocked:` `changed:` `expires:` (days) |
| Looks | `vault` `cipher`, and every look of `field!` |

- Nothing is sent, saved or logged. The strength is an estimate for 10,000 guesses a second. It does not know leaked passwords.
- Made passwords use the browser's `crypto.getRandomValues`. If a browser has none, no password is made.
- `tries:` and `locked:` only show a state. Your server must count and refuse.
- `copy_for:` empties the clipboard only while the page is open and in front. Clipboard history apps may keep a copy.
- `cipher` is only a look. It does not encrypt.

## Search

`searchbox!()` is a plain search field. With `results:` it opens a panel, finds words with small mistakes, marks the letters that match and works with the arrow keys, Enter, Esc and Tab.

```rust
let docs = vec![
    hit("Routing").note("Files become pages").icon(icons::folder()).group("Docs").tag("type:guide").to("/docs/routing"),
    hit("Ada Lovelace").note("Engineering").icon("👩‍💻").group("People").end("Online"),
];
searchbox!("Search", results: docs.clone(), browse, complete, hotkey: "/", onpick: move |name| open(name))
searchbox!("Files", results: docs.clone(), scopes: ["All", "Docs", "People"], tokens: [("type", "guide, pdf")], filters: filters)
searchbox!("Commands", overlay, first, hotkey: "mod+k", results: docs.clone(), actions: [hit("New file").end("⌘N").run(move || create())])
searchbox!("People", remote, min: 2, results: people.get(), loading: busy.get(), settle: move |text| find(text))
searchbox!("Ask", ask: move |text| question(text), answer: answer.get(), loading: thinking.get())
```

| | Words and settings |
| :--- | :--- |
| One result | `hit("…")` with `.note()` `.icon()` `.picture()` `.group()` `.badge()` `.end()` `.to()` `.run()` `.value()` `.words()` `.tag()` `.about()` `.cover()` `.fact()` |
| Results | `results:` `onpick:` `browse` `first` `limit:` `total:` `took:` `all:` `complete` `suggest:` |
| Before typing | `recents: state` or `recent: "key"`, `trending:` `actions:` |
| Nothing found | `empty:` `empty_hint:` `mean:` `empty_button:` `onempty:` |
| Narrowing down | `tokens:` `filters:` `onfilter:` `facets:` `scopes:` `scope:` `onscope:` `sorts:` `sort:` `onsort:` |
| When it searches | `settle:` `wait:` `min:` `on_enter` `enter:` `remote` `loading:` |
| Inside the field | `button:` `send` `voice` `image:` `scan:` `hotkey:` |
| Asking an AI | `ask:` `answer:` `questions:` `sources:`. Your code gives the answer |
| Panel | `preview` `grid` `columns:` `compact` `side:` `width:` `overlay` `full` |
| Places | `hero` `header` `sidebar` `toolbar` `appbar` `fold` |

`overlay` and `full` are fixed to the screen. Do not put them inside an element with a transform, a filter or a blurred background, because it becomes their frame.

## Longer texts

```rust
textbox!("Bio", bind: bio, rows: 2, grow, most: 8, max: 280)
textbox!("Post", bind: post, markdown, preview, fullscreen, undo, counts: ["words", "time"])
textbox!("Ask", hide_label, prompt, orbit, empties, attach: move |_| choose(), files: files, models: [("Fast", "Quick answers"), ("Deep", "Thinks longer")], enter: move |text| ask(text))
textbox!("Reply", hide_label, chat, emoji, reply_to: "Ada: see you at five", unreply: move |_| {}, enter: move |text| send(text))
textbox!("Comment", hide_label, expand, grow, picture: "/me.jpg", button: "Post", empties, enter: move |text| post(text))
textbox!("Essay", goal: 500, grow)
textbox!("Script", code, copy, tab: 4)
textbox!("Notes", paper, remember: "my-notes")
```

| | Words and settings |
| :--- | :--- |
| Size | `rows:` `grow` `most:` (most rows) `fixed` `fullscreen` `expand` |
| Counting | `max:` `counter` `counter_ring` `counter_bar` `soft_max` `warn_at:` `goal:` `tokens:` `counts: ["characters", "words", "lines", "sentences", "time"]` |
| Markdown | `markdown` `preview` `view: "write"` `"preview"` `"split"`, `toolbar: "top"` `"bottom"` `"floating"`, `tools: ["bold", "list", "link"]` |
| Lists while typing | `mentions:` with `@`, `hashtags:` with `#`, `commands:` and `templates:` with `/` at the start of a line, `emoji` with `:`, `suggest:` for grey text that the right arrow takes, `empty:` `pick: \|text\| …` |
| Message box | `send` `prompt` `chat` `button:` `button_icon:` `empties` `voice` `attach:` `files:` `detach:` `models:` `model:` `onmodel:` `ideas:` `thinking:` `picture:` `reply_to:` `unreply:` |
| Events | `enter: \|text\| …` `settle: \|text\| …` `wait: 500` `stop: \|text\| …` `valid: state` |
| Checks | `rules: ["min 20", "min_words 5", "max_words 50", "max_lines 10", "no_links"]` and every rule of `field!`, `check: \|text\| …` `checklist` `live` `tick` `good:` `warn:` |
| Tools | `undo` `clear` `copy` `paste` `tidy` |
| Status | `status: "saving"` `"saved"` `"failed"` or your own word, `online` `remember:` |
| Looks | `paper` `ruled` `letter` `note` `code`, and every label, look and animation of `field!` |

`enter:` runs on Enter in `send`, `prompt` and `chat`, where Shift and Enter starts a new line. In every other box it runs on Ctrl or Cmd and Enter. The preview is built from parts, so HTML that somebody types is shown as text and never runs.

## Number inputs

```rust
stepper!("Guests", bind: guests, min: 0, max: 10)
stepper!("Price", bind: price, currency: "USD", step: 5, undo, settle: move |n| save(n))
stepper!("Weight", bind: weight, unit: "kg", units: ["kg", "lb"], decimals: 1)
stepper!("Volume", value: 64, dial, percent, min: 0, max: 100, warn_at: 80, danger_at: 95)
stepper!("Coffee", bind: bag, cart, max: 5, add_text: "Add to bag")
steppair!("Budget", bind: (low, high), min: 0, max: 100, gap: 10, currency: "USD")
stepgroup!("Guests", bind: party, total: 6, rows: [("Adults", "13 or above"), ("Children", "2 to 12")])
```

| | Words and settings |
| :--- | :--- |
| Layout | `stacked` `arrows` `split` `vertical` `hero` `dial` `drum` `cart` `row` |
| Changing it | `step:` `big_step:` `small_step:` `presets:` `adds:` `slider` `scrub` `undo` `reset` `nowheel`; hold a button, use the arrow keys, or type a sum such as `12*3` or `+10%` |
| Limits | `min:` `max:` `only:` `snap` `wrap` `stock:` `warn_at:` `danger_at:` `warn:` |
| Meaning | `unit:` `units:` `measure:` `currency:` `percent` `prefix:` `suffix:` `decimals:` `grouped` `indian` `comma` `compact` `signed` `nullable` `unlimited` |
| Around it | `price:` `before:` `less_is_good` `note:` `hint:` `error:` `good:` `tick` `loading:`, and the names and skins of `field!` |
| Events | `settle:` `wait:` `limit:` `enter:` `onunit:` |

These keep state too, so they cannot sit inside an `if` or a loop.

## Selects

```rust
selectbox!("Country", options: ["India", "Japan", "Peru"], bind: country)
selectbox!("Ship to", kind: "country", recent: ["IN"], starred: ["US"], clear)
selectbox!("Workspace", kind: "account", card, items: [("Acme Inc", "Owner"), ("Personal", "Only you")], action: "Add a workspace", act: move |_| open.set(true))
selectbox!("Office", tree, find, options: ["Asia/India/Mumbai", "Asia/Japan/Tokyo", "Remote"])
selectbox!("Customer", options: found.get(), search: ask, find_from: 2, loading: busy.get(), failed: failed.get(), retry: ask)
selectbox!("Role", options: ["Viewer", "Owner"], confirm: "Owners can delete the whole team.", risky: ["Owner"])
```

| | Words and settings |
| :--- | :--- |
| How it looks closed | `chip` `card` `button` `inline` `icon_only` `ghost` `fit`, and the names and skins of `field!` |
| Without a floating list | `segments` (turns into a select in a narrow box) `wheel` |
| Ready lists | `kind:` with `country` `currency` `language` `timezone` `theme` `priority` `status` `month` `weekday` `hour` `color` `size` `model` `account`; `only:` keeps a few |
| Each option | `values:` `hints:` `icons:` `images:` `dots:` `badges:` `details:` `meters:` `about:` `also:` `items:` `off:` `off_why:` |
| Order | `groups:` `fold` `sticky` `tree` `recent:` `starred:` |
| Finding | `find` `count` `find_text:` `find_from:` `search:` `wait:` `loading:` `failed:` `retry:` `more:` `make` `made:` `empty:` `page_size:` |
| The list | `list:` `columns:` `place:` `animate:` `sheet` `tall:` `foot:` `action:` `act:` |
| Changing it | `clear` `undo` `again` `steps` `default:` `reset` `confirm:` `risky:` `lock:` |
| Around it | `hint:` `error:` `good:` `warn:` `missing:` `corner:` `prefix:` `suffix:` `optional` `hide_label` |
| Events | `change:` `trying:` `opened:` `closed:` |

A select sends its value with a form through a hidden input when it has a `name:`. A form reset does not reach it: set
the `bind:` state yourself in the form's `onreset:`. A select keeps state too, so it cannot sit inside an `if` or a loop.
A click, Enter and Space open the list above everything; the arrow keys open it in place, where a parent with a
`transform` can cover it, or cut it off with `overflow: hidden`.

## Comboboxes

A text field with a list under it. People can type anything; with `strict` only what is in the list stays.

```rust
combo!("City", options: ["Paris", "Tokyo", "Lima"], bind: city)
combo!("Ship to", kind: "country", strict, undo, clear)
combo!("Due date", kind: "date", bind: due)
combo!("Email", kind: "email", domains: ["acme.com", "gmail.com"])
combo!("Project name", suggest: |text| vec![format!("{text}-app"), format!("{text}-api")])
combo!("Customer", options: found.get(), search: ask, loading: busy.get(), failed: failed.get(), retry: ask)
combo!("Topic", options: topics.get(), strict, make, made: move |name| topics.update(|all| all.push(name)))
combo!("Go to", stay, tabs, legend, items: [("Home", "Start page")])
```

| | Words and settings |
| :--- | :--- |
| Typing | `strict` `first` (Enter takes the first match) `complete` (grey rest of the word; Tab or the right arrow takes it) `quiet` (opens after the first letter) `join:` (several words in one field) |
| Reads what people write | `kind:` with `date` `time` `email` `math` `unit`; `every:` `hour24` `today:` `domains:` |
| Ready lists | the lists of `selectbox!`, such as `kind: "country"`; `only:` keeps a few |
| Your own suggestions | `suggest:` gets the typed text and returns the list |
| Finding on a server | `search:` `wait:` `find_from:` `loading:` `failed:` `retry:` `more:` |
| Each option | `values:` `hints:` `icons:` `images:` `dots:` `badges:` `details:` `meters:` `about:` `also:` `items:` `off:` `off_why:` |
| Order | `groups:` `tabs` `fold` `sticky` `recent:` `starred:` `remember:` (keeps the last picks in the browser) |
| The list | `stay` (always open, in the page) `legend` `sheet` `list:` `columns:` `place:` `animate:` `tall:` `foot:` `action:` `act:` `empty:` `count` `page_size:` |
| Changing it | `clear` `undo` `default:` `reset` `lock:` `make` `made:` |
| Around it | `hint:` `error:` `good:` `warn:` `missing:` `corner:` `icon:` `prefix:` `suffix:` `optional` `hide_label`, and the names and skins of `field!` |
| Events | `oninput:` on every key; `change:` after a pick or on leaving; `trying:` `opened:` `closed:` |

The list opens in place, so a parent with a `transform` can cover it, or cut it off with `overflow: hidden`. A combobox
keeps state, so it cannot sit inside an `if` or a loop. `kind: "date"` counts from the UTC day; give `today:` to use
another one.

## Checkboxes

```rust
check!("Email me", hint: "Once a week", bind: news, card, face: icons::mail)
check!("Delete my account", confirm: "This cannot be undone.", yes: "Delete", undo, danger)
check!("I have read this", hold: 900, mark: "scribble")
check!("Ship to another address", reveal: field!("Address"))
checkgroup!("Send reports to", options: ["Ana", "Ben", "Chen"], all, invert, undo, counter, bind: people)
checkgroup!("Extras", options: ["Bag", "Lunch"], prices: [24.0, 12.5], unit: "$", total: "Total", rows)
checkgroup!("Files", options: ["Site/Home", "Site/About", "Notes"], tree, fold, find)
checkgroup!("Permissions", options: ["Orders", "Team"], across: ["Read", "Write"], paint)
checkgroup!("Shopping", options: ["Milk", "Rice"], other: "Add something", strike, sink, remember: "shopping")
```

| `check!` | Words and settings |
| :--- | :--- |
| Shape | `card` `tile` `chip` `row` `end` `full` `hide_box` `hide_label` |
| Paint | `soft` `outline` `ghost` `gradient` `glass`, `glow` `neon` `aurora` `holo` `clay` `raised` `cyber` `crystal` `terminal` `sketch` |
| The mark | `mark:` with `check` `cross` `plus` `double` `scribble` `dot` `square` `star` `heart` `bolt` `flag`; `icon:` `off_icon:` |
| Motion | `motion:` with `pop` `jelly` `flip` `spin` `stamp` `jump` `tada` `none`; `burst` `ripple` `halo` `fill` `sound` `haptic` |
| Beside it | `hint:` `face:` `image:` `badge:` `detail:` `tip:` `on_text:` `on_hint:` `strike` `optional` |
| Before it changes | `confirm:` `yes:` `no:` `hold:` `lock:` `readonly` `loading` |
| After it changes | `undo` `off_after:` `reveal:` `remember:` `change:` |
| Messages | `error:` `missing:` `good:` `warn:` |

| `checkgroup!` | Words and settings, on top of the looks above |
| :--- | :--- |
| Shape | `horizontal` `cards` `chips` `tiles` `rows` `swatches` `columns:` `tall:` |
| Each option | `values:` `hints:` `icons:` `images:` `badges:` `details:` `dots:` `tones:` `also:` `items:` `keys:` |
| Ready lists | `kind:` with the lists of `selectbox!`; `only:` keeps a few |
| Order | `groups:` `heads` `fold` `folded` `tree` `across:` (a table) `show:` `sink` |
| Ticking many | `all` `invert` `clear` `undo` `presets:` `paint` (drag), and Shift-click in every group that uses a new setting |
| Limits | `min:` `max:` `required` `fixed:` `alone:` `off:` `off_why:` `lock:` |
| Sums | `counter` `progress` `prices:` `unit:` `total:` |
| Finding and adding | `find` `find_text:` `other:` `made:` |
| Loading | `loading` `failed:` `retry:` |

A checkbox with only its older settings stays as light as before. With any of the newer ones it keeps state, so it cannot
sit inside an `if` or a loop.

## Radio groups and switches

```rust
radios!("View", segments, options: ["Day", "Week", "Month"], bind: view)
radios!("Plan", cards, glide, columns: 3, options: ["Hobby", "Team"], details: ["Free", "$20"], best: "Team")
radios!("How was it?", scale, options: ["1", "2", "3", "4", "5"], ends: ["Bad", "Great"])
radios!("Pay with", rows, options: ["Card", "Bank"], panels: [p!["Card number"], p!["IBAN"]])
radios!("Role", options: ["Viewer", "Owner"], risky: ["Owner"], confirm: "An owner can delete everything.", undo)
radios!("Capital of Peru?", options: ["Quito", "Lima"], answer: "Lima", why: "Quito is in Ecuador.")
radios!("Theme", theme, segments)
switch!("Dark mode", theme, shape: "sky")
switch!(shape: "words", inside: ["Monthly", "Yearly"], bind: yearly)
switch!("Wi-Fi", card, face: icons::wifi(), hint: "Off", on_hint: "Connected")
switch!("Public page", confirm_off: "Links will stop working.", undo)
```

| `radios!` | Words and settings, on top of the looks of `checkgroup!` |
| :--- | :--- |
| Shape | `horizontal` `cards` `tiles` `chips` `rows` `swatches` `segments` `scale` `track` `columns:` `tall:` `glide` |
| Each option | `values:` `hints:` `icons:` `images:` `badges:` `details:` `dots:` `tones:` `also:` `items:` `keys:` `best:` `best_text:` `panels:` |
| Ready lists | `theme` for a whole theme picker; `kind:` with the lists of `selectbox!`; `only:` keeps a few |
| Order | `groups:` `tree` `fold` `folded` `show:` `find` `find_text:` `other:` `made:` |
| Before it changes | `confirm:` `risky:` `yes:` `no:` `off:` `off_why:` `lock:` `readonly` |
| After it changes | `undo` `clear` `remember:` `change:` |
| Quiz and poll | `answer:` `why:` `again`; `votes:` `results` |
| Words around it | `ends:` `hint:` `error:` `missing:` `good:` `warn:` `prices:` `unit:` `total:` |
| Loading | `loading` `failed:` `retry:` |

| `switch!` | Words and settings, on top of the looks of `check!` |
| :--- | :--- |
| Shape | `shape:` with `slim` `line` `block` `inset` `rocker` `power` `sky` `words`; `card` `tile` `row` `left` `full` |
| Words and icons | `inside:` `sides:` `icons` `icon:` `off_icon:` `off_color:` `face:` `on_text:` `on_hint:` |
| Motion | `motion:` with `stretch` `jelly` `jump` `roll` `bounce` `slow` `none`; `burst` `ripple` `halo` `sound` `haptic` |
| The page theme | `theme`, or `theme: "wipe"` `"fade"` `"none"` |
| Before it changes | `confirm:` `confirm_off:` `yes:` `no:` `hold:` `lock:` `readonly` `loading` |
| After it changes | `undo` `off_after:` `reveal:` `remember:` `hotkey:` `change:` |

As with checkboxes, the older settings alone stay light, and any newer one keeps state, so it cannot sit inside an `if` or
a loop. A quiz answer is part of the page, so people who look for it can find it.

## Segmented controls and sliders

```rust
segment!("View", shape: "underline", blue, options: ["Overview", "Activity", "Files"], bind: view)
segment!("Open", expand, options: ["Search", "Files"], icons: [icons::search(), icons::folder()])
segment!("Features", every: 4, options: ["Fast", "Safe"], panels: [p!["Ready early."], p!["Checked first."]])
segment!("Theme", theme: "circle", icons_only, pill)
slider!("Brightness", shape: "bar", value: 65, amber, icon: icons::sun(), suffix: "%")
slider!("Room", shape: "dial", min: 16, max: 30, step: 0.5, zones: [18, 24, 30], tones: ["blue", "emerald", "red"])
slider!("Storage", stops: [5, 50, 200, 1000], names: ["5", "50", "200", "1 TB"], suffix: " GB")
slider!("Price", curve: "log", min: 1, max: 100000, kind: "USD", field, snap, reset: 500)
slider!("Seats", max: 50, limit: 25, limit_text: "The Team plan stops at 25 seats", done: move |seats| save(seats))
```

| `segment!` | Words and settings |
| :--- | :--- |
| Shape | `shape:` with `underline` `ring` `blocks` `tab` `lamp` `dock` `dots`; `vertical` `stack` `fit` `full` `heading` |
| Motion | The highlight stretches, or `motion:` with `slide` `jelly` `bounce` `fade` `slow` `none` |
| Each option | `values:` `icons:` `images:` `badges:` `details:` `hints:` `dots:` `tones:` `keys:` `panels:`; `icons_only` `expand` `shrink` |
| Moves itself | `every:` in seconds; `drag` to slide across |
| Ready lists | `theme` for a theme switch; `kind:` and `only:` as in `radios!` |
| Before it changes | `confirm:` `risky:` `yes:` `no:` `off:` `off_why:` `lock:` `readonly` `loading` |
| After it changes | `undo` `clear` `remember:` `change:` `good:` `warn:` `missing:` |

| `slider!` | Words and settings |
| :--- | :--- |
| Shape | `shape:` with `bar` `line` `wave` `blocks` `wedge` `ruler` `pill` `arc` `dial`; `vertical` `reverse` |
| How it reads | `kind:` with a currency code, `percent` `number` `compact` `time` `clock` `size`; `prefix:` `suffix:` `places:` `show:` |
| Where it stops | `stops:` `curve:` `names:` `at:` `snap` `limit:` `limit_text:` |
| What it shows | `from:` `bubble` `pinned` `ends` `marks` `chart:` `buffer:` `compare:` `compare_text:` `track:` |
| Changes with the number | `zones:` `tones:` `says:` `faces:` |
| Other ways to set it | `field` `buttons` `reset:` `undo` `play:` `repeat` `keys:` `low_icon:` `high_icon:` |
| Telling your code | `change:` while it moves, `done:` when it stops, both with the number; `remember:` |

Both take `glow` `neon` `aurora` `clay` `raised`, and every style, color, size and corner. The older settings alone stay
light. Any newer one keeps state, so it cannot sit inside an `if` or a loop. A `limit:` in the browser helps people; your
server has to check it too.

## Range sliders and ratings

```rust
range!("Price", bind: (low, high), max: 500, kind: "USD", drag, field, open, chart: [2, 5, 9, 7, 3], undo)
range!("Sleep", shape: "ring", kind: "clock", max: 1440, step: 15, value: [1380, 420], names: ["12 AM", "6 AM", "12 PM", "6 PM"])
range!("Budget", value: [40, 65, 85], push, split, suffix: "%", parts: ["Rent", "Food", "Fun", "Savings"])
range!("Stay", min: 1, max: 30, gap: 2, most: 14, length: " nights", done: move |from, to| search(from, to))
stars!(bind: score, half, clear, burst, says: ["Awful", "Bad", "Okay", "Good", "Great"])
stars!(shape: "numbers", min: 0, max: 10, tones: ["red", "amber", "green"], low_name: "Not likely", high_name: "Very likely")
stars!(heading: "Rate your delivery", tags: ["On time", "Friendly"], low_tags: ["Late", "Rude"], thanks: "Thank you")
stars!(summary, chart: [820, 210, 64, 20, 31], count_word: "reviews", filter: move |score| show_only(score))
```

| `range!` | Words and settings |
| :--- | :--- |
| Shape | `shape:` with `ring` `dial` `arc` `bar` `line` `wave` `blocks` `wedge` `ruler` `pill`; `vertical` `reverse` |
| Both thumbs at once | `drag` the colored part; `presets:` with `preset_at:`; `play:` `repeat`; `clear` `reset:` |
| When they meet | `gap:` `push` `swap` `most:` `fixed: "low"` |
| More thumbs | Three to nine numbers in `value:`, with `parts:` `tones:` `split` |
| What it says | `kind:` `prefix:` `suffix:` `places:` `show:` `length:` `any:` `open` `bubble` `pinned` `ends` `marks` |
| On the track | `chart:` `compare:` `compare_text:` `limit:` `limit_text:` `stops:` `curve:` `names:` `at:` `snap` `icons:` |
| Other settings | `field` `undo` `readonly` `lock:` `loading` `remember:` `low_name:` `high_name:` `captions:` |
| Telling your code | `change:` while it moves and `done:` when it stops, with both numbers; `all:` with every thumb |

| `stars!` | Words and settings |
| :--- | :--- |
| Shape | `shape:` with `star` `heart` `flame` `bolt` `diamond` `leaf` `crown` `drop` `circle` `square` `bar` `numbers` `faces` `thumbs`, or your own `icon:` `icons:` |
| How fine | `half` or `step: 0.1`; `max:`, and `min: 0` for `numbers` (start a bound state at -1) |
| Motion | `motion:` with `pop` `jump` `spin` `flip` `jelly` `tada` `none`; `burst` |
| Words and colors | `heading:` `hint:` `says:` `empty:` `tones:` `low_name:` `high_name:` `score` `count:` `count_word:` |
| After the score | `tags:` `low_tags:` `low:` `ask:` `low_ask:` `picked:` `thanks:`, and anything you put inside |
| Showing a score | `readonly` draws any part of a star; `compact`; `summary` with `chart:` and `filter:` |
| Rules | `clear` `undo` `once` `required` `lock:` `loading` `remember:` `error:` `good:` `warn:` |
| Telling your code | `change:` while dragging and `done:` when it settles, both with the score |

Both take `glow` `neon` `aurora` `clay` `raised`, and every style, color, size and corner. The older settings alone stay
light. Any newer one keeps state, so it cannot sit inside an `if` or a loop. `once`, `lock:` and `limit:` help people in
the browser; your server has to check them too.

## File uploads

```rust
upload!("Drop your photos here", bind: photos, multiple, accept: "images", max: 5, max_size: "10MB", preview, undo)
upload!("Send files", multiple, url: "/api/files", tries: 3, chunk: "5MB", totals, done: move |file| save(file.reply))
upload!("Your album", shape: "grid", multiple, sort, turn, preview, clear)
upload!("Your photo", shape: "avatar", crop)
upload!("Page cover", shape: "cover", crop: 3, shrink: 1600, convert: "webp")
upload!("Reports", multiple, manual, url: "/api/files", send_text: "Send them now")
upload!("Your documents", multiple, name: "docs", files: [("cv.pdf", "/files/cv.pdf", 48210)])
```

Without `url:` the files travel with your form, and the form gets exactly what is in the list. With `url:` each file is
sent by itself as a form with the file under `file`, so the route reads it with `upload("file")`. The text it answers
with becomes `file.reply`, and goes into a form around it under `name:`.

| `upload!` | Words and settings |
| :--- | :--- |
| Shape | `shape:` with `grid` `avatar` `cover` `bar` `button`; `compact`; `ratio:` `full` `nolist` |
| What it takes | `accept:` with types or `images` `videos` `audio` `documents` `sheets` `slides` `archives`; `multiple` `twice` |
| Limits | `max:` `max_size:` `min_size:` `max_total:` `min_width:` `min_height:` and your own `check:` |
| Ways to add | click, drop, `paste` `page` `folder` `camera` |
| In the list | `preview` `sort` `undo` `clear` `totals`, and `files:` for the ones you already have (a form gets them as `name_kept`) |
| Pictures | `crop` or `crop: 1.5`, `turn` `shrink:` `quality:` `convert:` with `webp` `jpg` `png` |
| Sending | `url:` or `address:` for each file, `method:` `field:` `headers:` `fields:` `raw` `at_once:` `tries:` `chunk:` |
| When | right away, or `manual` with `send_text:`; `pretend` plays the progress and sends nothing |
| Messages | `error:` `good:` `warn:` `lock:` `loading` `drop_text:` |
| Telling your code | `change:` and `all:` with every file; `done:` `failed:` `refused:` `removed:` with one |

`bind:` takes a `State` of `Vec<String>`, `String`, `Vec<Upfile>` or `Option<Upfile>`. With `chunk:` each part comes with
the fields `upload_id`, `part`, `parts` and `size`, and a file can be paused. It keeps state, so it cannot sit inside an
`if` or a loop. All limits help people in the browser; your server has to check every file again. To send to another
website, allow it in your app's security settings first. It needs the OTTTTER release after 0.1.3.

## Color pickers

```rust
swatch!("Accent", bind: accent)
swatch!("Paint", bind: paint, inline, alpha, recent, saves, undo, remember: "paint")
swatch!("Wheel", bind: accent, shape: "wheel", format: "oklch")
swatch!("Background", bind: background, gradient)
swatch!("Brand", bind: brand, shades, harmony, contrast: "#ffffff")
swatch!("Team", presets: ["Sunset #f97316", "Ocean #0ea5e9"], shape: "none", closes)
```

The panel is the library's own: a field to drag in, sliders, a screen color dropper, codes to type and copy, and
palettes. `bind:` takes a `State<String>` and keeps `#rrggbb`. People can type any CSS color, such as `#f97316`,
`rgb(249 115 22)`, `oklch(0.7 0.19 47)` or `tomato`.

| `swatch!` | Words and settings |
| :--- | :--- |
| What you drag in | `shape:` with `area` `wheel` `ring` `grid` `sliders` `none`; `sliders` next to any of them; `width:` `height:` in pixels |
| The button | `trigger:` with `button` `field` `bar` `dot`, or `inline` for no button; `nohex` `named` |
| Formats | `format:` and `formats:` with `hex` `rgb` `hsl` `oklch` `hsb` `cmyk`; `store:` with `hex` `rgb` `hsl` `oklch` for your state |
| Opacity and gradients | `alpha`; `gradient` keeps a whole CSS gradient in your state |
| Palettes | `presets:` `groups:` `columns:`, and `palettes:` with `basic` `pastel` `vivid` `earth` `gray` `skin` |
| Kept colors | `recent` `saves` `saved:` and `remember:` for this browser |
| Ideas | `shades` with a CSS copy button, `harmony`, `contrast:` with `ratio:` and a fix |
| Changing one's mind | `undo` `random` `clear` with `empty:`, `confirm` for Apply and Cancel, `closes` |
| Leave out | `nocode` `nocopy` `nodropper`; `native` adds the browser's own picker |
| Messages | `error:` `good:` `warn:` `lock:` `hint:` `loading` `readonly` `required` |
| Telling your code | `change:` while dragging, `done:` once at the end, `kept:` with the saved colors |
| Skins | `glow` `neon` `aurora` `clay` `raised`, and every color, size and corner |

The screen dropper works in Chrome and Edge. Elsewhere the button says so and goes away. It keeps state, so it cannot
sit inside an `if` or a loop.

## Tags

```rust
tags!("Skills", bind: skills, suggest: ["Rust", "WebAssembly"], sortable, editable, undo, clear)
tags!("Invite", bind: people, kind: "email", faces, leave, max: 5, action: "Send", act: move |all| send(all))
tags!("Labels", only, suggest: [("🐞", "Bug", "Something broke", "Work")], auto_tones)
tags!("Names", write: "lower", rules: ["min 3"], check: |tag: String| if tag == "admin" { "Taken" } else { "" })
```

`bind:` takes a `State<Vec<String>>`. Enter or a comma adds a tag and a pasted list adds them all. Use
`split: "none"` when a tag may hold a comma.

| `tags!` | Words and settings |
| :--- | :--- |
| What a tag is | `kind:` with `email` `url` `domain` `phone` `number` `ip` `hashtag` `mention` `color` `pair` `username` `slug` `date` `time`; `split:`; `write:` with `lower` `upper` `title` `slug` `snake` |
| Suggestions | `suggest:` `quick:` `only` `empty:` `find_from:` `noghost`, and `search:` with `loading:` for your server |
| Checks | `rules:` `check:` `shortest:` `longest:` `min:` `max:` `exact` `repeat`; `loose` keeps wrong tags in red; `pending:` `wrong:` for your server's answer |
| Changing tags | `sortable` `editable` `sorts` `copy` `clear` `undo` `leave` `careful` `pull` `fixed:` |
| Where they go | `place:` with `below` `above` `rows`; `shown:` `one_line` |
| How they look | `tones:` `auto_tones` `badges:` `faces` `icon:` `prefix:` `suffix:`, every color, look, size and corner |
| Skins and motion | `glow` `neon` `aurora` `clay` `raised` `crystal`; `animate:` with `slide` `drop` `flip` `blur` `stamp` `none`; `haptic` `sound` |
| Messages | `hint:` `error:` `good:` `warn:` `lock:` `loading` `readonly` `required` `optional` `counter` |
| Telling your code | `change:` with the whole list, `added:` `removed:` `refused:` with one tag, `act:` for the button of `action:` |
| Forms and memory | `name:` `join:` `each`, `remember:` for this browser, `hotkey:` |

On the keyboard: left arrow walks into the tags, Shift and arrows pick several, Delete removes them, Alt and arrows
move one, F2 edits. On a touch screen, tap a tag and use the two arrows that appear to move it.

## Login forms

```rust
authcard!(app: "Acme", mascot, remember_me, with: ["password", "magic", "passkey"], social: ["Google", "GitHub"],
    bind: screen, loading: busy.get(), error: error.get(), submit: move |auth: Auth| sign_in(auth))
authcard!("Welcome back", split, email_first, sso: [("globex.com", "Globex")], quote: "…", quote_by: "Maya Chen")
authcard!(screen: "signup", confirm, rules: ["min 10", "digit"], extra: [("Company", "Engines Ltd")], terms: span!["I agree"])
authcard!("Sign in", field!("Email", kind: "email"), password!("Password"))
```

The first three draw their own fields, check them and hold every screen: sign in, sign up, forgot, sent, code, new
password, two-step, workspace and done. The last one is a light card around your own fields; `flow` adds the rest.

`submit:` gets an `Auth` with `screen` `way` `email` `phone` `name` `password` `code` `remember` `org` `invite` and
`get("Company")` for your extra fields. Give back a screen name to go there, or nothing for the usual next one. While
`loading:` is true the card waits. An `error:` shakes the card, moves the focus to the field and keeps the typed text.
The component never talks to a provider and never stores a password: your code does the signing in.

| `authcard!` | Words and settings |
| :--- | :--- |
| Ways in | `with:` with `password` `magic` `code` `passkey` `phone` `sso`; `email_first` `username`, `sso:` for company emails, `social:` `social_look:` `social_shown:` `social_first` `vivid` `links:` |
| Screens | `bind:` or `screen:` with `login` `password` `magic` `mail` `phone` `sso` `signup` `forgot` `sent` `code` `reset` `app` `text` `key` `backup` `org` `accounts` `done`; `change:` |
| Sign up | `confirm` `noname` `invite` `invited` `extra:` `rules:` `terms:`; `nosignup` `noforgot` hide the links |
| Codes and two steps | `code_length:` `resend:` `dial:` `two:` with `app` `text` `key` `backup` |
| People and places | `accounts:` `forget:` `orgs:` `org_new:` `email:` |
| Messages | `error:` `good:` `warn:` `note:` `wrong:` for one field, `tries:` `wait:` `passed:` |
| Layouts | `split` `cover` `glass` `float` `bento` `minimal` `compact` `drawer` `plain`; `flip` `start` `full` |
| Beside the form | `quote:` `quote_by:` `quote_role:` `quote_face:` `points:` `stats:` `photo:` `side:`, `backdrop:` with `aurora` `mesh` `beams` `grid` `stars` `waves` `dots` `none` |
| Skins and motion | `glow` `neon` `aurora` `clay` `raised` `crystal` `terminal`; `mascot` `morph` `beam` `haptic` `sound` |
| Around it | `logo:` `aside:` `footer:` `corner:` `status:` `secured:` `inbox`, `texts:` for any words in any language |
| Memory | `remember_me` for the tick, `remember:` keeps the last used way in this browser, `remember_email` the email too |

`autofocus` and `hotkey:` move the focus into the form. Password managers and passkeys find the right fields.
## Form sections

```rust
formset!("Address", card, cols: 6, spans: ["full", 3, 3], progress, field!("Street", required), field!("City"), field!("State"))
formset!("Checkout", steps, review, boxed,
    formset!("Contact", field!("Email", required)),
    formset!("Gift note", optional, field!("Message")),
    send: "Place order", thanks: p!["Order placed"], onsubmit: move || order())
formset!("Team", card, bind: people, item: "Person", max: 6, sortable, copies,
    row: |row| [field!("Email", bind: row.text("email")), switch!("Admin", bind: row.on("admin"))])
formset!("Profile", track, field!("Name", bind: name), save: move || save(), saved: done.get())
```

The section is a real `<fieldset>`. Columns follow the width of the section, not the screen. A plain section adds no
handlers and works on a page that never starts WebAssembly.

| `formset!` | Words and settings |
| :--- | :--- |
| Layouts | `card` `boxed` `split` `right` `inset` `table` `notch` `rail` `banner` `panel` `bento` `compact` `wide`; `cols:` `spans:` `flow`; `tight` `roomy` `center` |
| Header | `text:` `level:` `icon:` `step:` `badge:` `eyebrow:` `face:` `cover:` `tools:` `help:` `learn:` `pinned` `progress` `done` |
| One part at a time | `steps` `ask` `tabs` `accordion`; `numbers` `dots` `segments` `bar` `rail`; `review` `free` `bare`; `check:` `titles:` `motion:` |
| Words on the steps | `next:` `back:` `skip:` `send:` `thanks:` `again:` |
| Open and close | `fold` with `open:` `summary:` `digest` `group:`; `switch`; `addable` with `add:` `remove:` |
| Repeated rows | `row:` `item:` `add:` `min:` `max:` `empty:` `numbered` `sortable` `copies` `heads:` `widths:` |
| Saving | `track` `save:` `discard:` `autosave:` `draft:` `remember:`, and `dirty:` `busy:` `saved:` `nudge:` to drive the bar yourself |
| Messages | `error:` `errors:` `faults` `good:` `warn:` `note:` |
| States | `disabled` `readonly` `skeleton` `required` `optional` `danger` `lock:` with `lock_title:` `unlock:` |
| Bottom row | `actions:` `actions_text:` `align:` `sticky` `footer:` |
| Skins | `glow` `neon` `aurora` `clay` `raised` `crystal` `glass` `paper` `terminal` `spotlight` `appear`, and every color, size, look and corner |
| Telling your code | `change:` with the rows, `moved:` with the step, `toggled:` when it opens or closes, `finish:` or `onsubmit:` at the end |

`bind:` holds what the section can change: `State<Vec<Entry>>` for rows, `State<usize>` for the step and `State<bool>`
for open or closed. Make rows with `entries([[("email", "ana@mail.com")]])` and read them with `get`, `number`, `on`
and `list`. Fields inside a closed `switch` or `addable` section are off, so the browser does not check or send them.
Sections with steps, rows or a save bar keep state, so they cannot sit inside an `if` or a loop.

## Time pickers

```rust
timepick!("Alarm", bind: alarm, face: "wheel", ampm)
timepick!("Table", bind: table, step: 30, chips, busy: ["19:00"], left: ["20:00=2 left"])
timepick!("Shift", bind: shift, range, face: "strip", shortest: "4h", longest: "12h")
timepick!("Cook for", bind: cook, duration, typed, presets: ["15m", "45m", "1h 30m"])
```

`bind:` takes a `State<String>` that holds "09:30" in 24 hours, "09:30:15" with `seconds`, "22:00,06:00" with `range`
and "08:00,20:00" with `many`.

| `timepick!` | Words and settings |
| :--- | :--- |
| Faces | `face:` with `wheel` `clock` `columns` `slots` `strip` `keypad` `parts`; `chips` makes a grid of the slots |
| What it holds | `range` `many` `duration` `seconds`; `most:` `shortest:` `longest:` `length:` |
| Which times | `min:` `max:` (also over midnight), `step:` `second_step:` `off:` `busy:` `only:` `left:` `check:` |
| Hints on times | `marks:` `notes:` `daylight` `live` `zones:` `home:` |
| Quick ways | `typed` `stepper` `now` `quick` `presets:` `clear` |
| How it opens | `inline` `confirm` `stay`, `trigger:` with `icon` `text` `big` |
| How it reads | `ampm` `h24` `format:` `lang:` |
| Skins and motion | `glow` `neon` `aurora` `clay` `raised` `crystal`; `animate:` with `slide` `drop` `flip` `blur` `none`; `haptic` `sound` |
| Messages | `hint:` `error:` `good:` `warn:` `lock:` `loading` `readonly` `required` `optional` |
| Forms and memory | `name:` `each`, `remember:` for this browser, `hotkey:` |

On the keyboard: left and right arrows change a closed field, Shift makes it an hour. In a drum or on the dial the up and
down arrows turn it, and A and P switch the half of the day.
## Date ranges

```rust
daterange!("Trip", bind: (from, to), min: "0", clear)
daterange!("Your stay", labels: ("Check-in", "Check-out"), count: "nights", prices: ["*=120", "sat=180"], off: ["2026-12-17"], across: false, shortest: 2, cheapest)
daterange!("Report", analytics, rolling, compare: "period", stepper, confirm, max: "0")
daterange!("Time off", typed, count: "workdays", remember: "time-off")
daterange!("Car rental", time, times: ("10:00", "10:00"), step: 15)
```

`bind:` takes two `State<String>` as a pair and `onchange:` reads "from,to". Dates look like `2026-12-04`, with
`T09:30` after them when you add `time`.

| `daterange!` | Words and settings |
| :--- | :--- |
| The field | `labels:` `placeholder:` `icon:` `format:` `count:` with `days` `nights` `workdays`; `typed` `split` `clear` `stepper` `underline`; `trigger:` with `chip` `text` `icon`; `inline` |
| The calendar | `months:` `scroll` `weeks` `sunday` `weekends` `fixed` `lang:` `today:` `snap:` with `week` `month`; `shift` drags the whole range |
| Rules | `min:` `max:` `off:` `only:` `shortest:` `longest:` `length:` `least:` `starts:` `ends:` `across: false` `one_day` `check:` |
| Quick picks | `quick` `analytics` `rolling` `presets:` `ranges:` |
| Prices and days | `prices:` `currency:` `cheapest` `marks:` `notes:` |
| Compare, flex and time | `compare:` with `period` `year`; `flex:`; `time` `ampm` `times:` `step:` |
| Telling your code | `change:` with "from,to", `picked:` with the name of a quick pick, `compared:` `flexed:`, and `confirm` to wait for Apply |
| Messages | `hint:` `error:` `good:` `warn:` `lock:` `loading` `readonly` `required` `optional` |
| Forms and memory | `name:` `names:` `join:`, `remember:` for this browser, `hotkey:` |
| Skins and motion | `glow` `neon` `aurora` `clay` `raised` `crystal`; `animate:` with `slide` `fade` `zoom` `flip` `none`; `haptic` `sound` |

On the keyboard: arrows move by a day or a week, Page Up and Page Down by a month, with Shift by a year, Enter picks and
Escape closes. With `typed`, either half reads `10 dec`, `next week`, `last 30 days` or `dec 4 - dec 9`.
## Date picker

```rust
datepick!("Check-in", bind: day, min: "0", max: "+2m", relative, stepper)
datepick!("Remind me", bind: day, typed, time)
datepick!("Book a call", bind: at, slots, hours: "09:00-17:00", taken: ["12:00"], off: ["weekends"])
datepick!("Date of birth", bind: born, birthday, parts)
datepick!("Table", bind: day, off: ["sun"], reasons: ["sun=We rest on Sundays"], marks: ["2026-12-11 violet Live jazz"], legend)
datepick!("Timesheet", bind: week, pick: "week")
```

`bind:` takes a `State<String>` that holds "2026-12-11", or "2026-12-11T15:00" with a time. `many` keeps the days
with commas; `pick:` holds "2026-W49", "2026-12", "2026-Q4" or "2026".

| `datepick!` | Words and settings |
| :--- | :--- |
| The field | a button by itself; `typed` reads "next fri" or "4 dec 3pm", `mask` writes the slashes, `parts` splits day, month and year; `stepper` `trigger:` `inline` `float` `prefix:` `suffix:` |
| Which days are open | `min:` `max:` `off:` `only:` `reasons:` `check:` `hours:` `taken:` |
| What days show | `marks:` `legend` `notes:` `holidays:` `weeks` `weekends` `months:` |
| Faster picking | `quick` `presets:` `natural` `birthday` `years` |
| Time | `time` `slots` `step:` `ampm` `zone:` |
| How much | `pick:` with `week` `month` `quarter` `year`; `many` with `limit:`; `confirm` |
| Beside the date | `relative` `countdown` `hint:` `error:` `good:` `warn:` `lock:` |
| Language | `lang:` `format:` `sunday` |
| Looks and motion | `glow` `neon` `aurora` `clay` `raised` `crystal` `underline`; `animate:` with `slide` `drop` `fade` `zoom` `flip` `none`; `place:` |
| Forms and memory | `name:` `submit:` with `iso` `us` `unix`; `required` `remember:` `hotkey:` |

In the closed field the arrow keys change the day and Delete clears it. In the calendar the arrows walk, Page Up and
Page Down turn the month and T goes to today. On a phone the calendar comes up as a sheet from the bottom.
## Calendars

```rust
calendar!("Pick your night", bind: night, min: "0", off: ["sun"], notes: ["2026-12-16=$75"], best)
calendar!(bind: trip, range, shown: 2, least: 2, most: 21, quick, clear)
calendar!("Team", plan: events, filters, search, groups: [("Work", "sky"), ("Home", "orange")])
calendar!(view: "week", work: "9-17", movable, create, events: [("Launch", "2026-12-10 11:00..12:30", "orange")])
```

`bind:` takes a `State<String>` with `"2026-12-04"`, or a `State<Vec<String>>` for `many`. `plan:` takes a
`State<Vec<CalEvent>>` and turns the month into an event calendar that writes every change back.

| `calendar!` | Words and settings |
| :--- | :--- |
| What a click picks | `many` `range` `week`, `pick:` with `month` `quarter` `year`; `least:` `most:` `across` |
| Which days are open | `min:` `max:` `off:` `only:`, and `why:` for the reason shown |
| What a day shows | `marks:` `notes:` `best` `heat:` |
| The month | `shown:` `month:` `weeks` `fixed` `inside` `weekends` `years` `first:` `lang:` `format:` |
| Quick picks | `today` `clear` `quick` `presets:` |
| Events | `events:` or `plan:`, `calevent(title, when)` with `.color()` `.group()` `.place()` `.person()` `.note()` `.link()` `.icon()` `.every()` `.until()` `.locked()` |
| Event views | `view:` `views:` with `month` `week` `day` `agenda` `year`; `hours:` `work:` `workdays` `step:` `tall:` `rows:` |
| What people may do | `movable` `create` `remove` `filters` `groups:` `search` `nocard` |
| How it looks | every color, look, size and corner; `glow` `neon` `aurora` `clay` `raised` `crystal`; `plain` `full`; `animate:` with `slide` `fade` `zoom` `flip` `none` |
| Messages | `hint:` `error:` `good:` `warn:` `lock:` `empty:` `words:` `loading` `readonly` `required` `optional` |
| Telling your code | `change:` `turned:` with the days shown, `opened:` `added:` `moved:` `removed:` with one event, `saved:` with all |
| Forms and memory | `name:` `each`, `remember:` for this browser, `hotkey:` |

On the keyboard: arrows walk the days, Page Up and Page Down the months, with Shift the years. Alt and arrows move the
focused event, with Shift too they change its end, and Delete removes it.

## Chips

`chip!` is one small label. `chips!` is a row of them that people pick from, sort, or filter with.

```rust
chip!("Rust", violet, icon: icons::code(), onclose: move || remove())
chip!("Remote", toggle, bind: remote)
chips!("Topics", ["Rust", "Design", "Music"], bind: topics, all: "All", max: 2)
chips!(bind: rules, clear, undo, filters: [
    filterby("Status").options(["Open", "Done"]).tones(["Open:sky", "Done:emerald"]),
    filterby("Price").number(),
])
```

`bind:` on `chips!` takes a `State<String>` to pick one or a `State<Vec<String>>` to pick many. Without a list, the
bound list is the row itself. In a filter bar every filter is one line of text, such as `Status:is:Open,Done`, and
`clause(text).fits(value)` tests it.

| `chip!` | Words and settings |
| :--- | :--- |
| Before the text | `icon:` `avatar:` `image:` `swatch:` `status:` `loading`, `key:` with `split` |
| After the text | `count:` with `max:`, `badge:` `shortcut:` `end:` |
| What it does | `href:` `onclick:` `onclose:` `close` `tip:` `progress:` `disabled` |
| Long text | dots, or `fade` `slide` `wrap` |
| On and off | `toggle` or `filter`, `bind:` `on_text:` `change:`; `pick:` for one of several chips with one state |
| Text | `edit` `copy` or `copy: "another text"` |
| Menus | `menu:` `value:` `multiple` `placeholder:`; `field:` `op:` `ops:` `tones:` `fields:` make a whole filter |
| Before it goes | `undo`, `confirm:` with `yes:` `no:`, `hold: 700` |
| How it looks | every color, look, size and corner; `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal`; `pulse` `shimmer` |
| Forms and memory | `name:` `remember:` `hotkey:` `haptic` `sound` |

| `chips!` | Words and settings |
| :--- | :--- |
| Options | text, `("Rust", 12)`, `(icon, "Rust")`, or `chipitem(text)` with `.value()` `.icon()` `.image()` `.avatar()` `.status()` `.swatch()` `.hint()` `.count()` `.color()` `.off()` `.fixed()` |
| Picking | `multiple` `min:` `max:` `required` `all:` `counter` |
| The row | `scroll` `lines:` `show:` `center` `bar` `cards` `suggest` `glide` `notick` |
| Changing the row | `close` `clear` `undo` `sortable` `add:` |
| Filter bar | `filters:` with `filterby(name)` and `.icon()` `.options()` `.ops()` `.tones()` `.many()` `.one()` `.text()` `.number()` `.date()` `.flag()` |
| Telling your code | `change:` `moved:` with the list, `added:` `removed:` `act:` with one text |
| Messages | `hint:` `error:` `good:` `warn:` `empty:` `loading` `readonly` `disabled` |

A plain chip, a link, a button, a count and a × are only HTML and CSS, so they fit any loop. `toggle` `filter` `edit`
`copy` `undo` `bind:` `pick:` `on_text:` `field:` `menu:` `confirm:` `hold:` `remember:` `hotkey:` `name:` `change:` and
every `chips!` keep state: in a loop or an `if`, give each one its own component. On the keyboard, arrows walk a row,
Alt and an arrow moves a chip, Delete removes it, and Enter renames one with `edit`.
## Avatars

```rust
avatar!("Ada Lovelace", src: "/ada.jpg", status: "online", lg)
avatar!("Ada Lovelace", art: "otter", caption, text: "Engineering", verified)
avatar!("Maya", art: "beam", segments: 4, seen: 1, below, size: 64, href: "/maya")
avatar!("Leo Park", status: "meeting", card, bio: "Builds the API", btn!("Message", sm))
avatar!("Ada Lovelace", menu: [item!("Profile", href: "/me"), item!("Sign out", danger)])
avatar!("Ada Lovelace", edit, bind: photo, field: "photo", max_size: "5MB", xxl)
```

A name is enough: the initials and the color come from it, and so does the picture when you ask for `art:`. If a photo
cannot load, the initials or the art stay. Only `edit`, `bind:` and `menu:` keep state, so give those a component of
their own inside a loop or an `if`. Everything else is plain HTML and CSS and works without WebAssembly.

| What | Words and props |
| --- | --- |
| The picture | `src:` `srcset:` `sizes:` `dark:` `hover:` `position:` `alt:` `contain` `logo` `zoom` `eager` `icon:` `emoji:` `initials:` |
| Drawn from the name | `art:` with `beam` `animal` `otter` `cat` `fox` `bear` `panda` `rabbit` `koala` `owl` `frog` `penguin` `bot` `mesh` `orb` `marble` `sunset` `waves` `planet` `bauhaus` `rings` `glyph` `pixel` |
| Size and shape | `xs` to `xl`, `xxl`, `size:` in pixels, `square`, `shape:` with `squircle` `hex` `octagon` `diamond` `flower` `clover` `shield` `heart` `blob` `arch` `leaf` |
| Status | `status:` `status_at:` `status_text:` `plain_dot` |
| Around it | `ring` `beam` `story` `segments:` `seen:` `live` `speaking` `progress:` `frame:` `bordered` |
| In the corners | `badge:` `badge_src:` `flag:` `badge_at:` `verified` `count:` `max:` `count_at:` `muted` `typing` `level:` `rank:` |
| Words beside it | `caption` `below` `text:` `tip:` `card` `bio:` `time:` `above` |
| Actions | `href:` `onclick:` `menu:` `edit` `bind:` `change:` `field:` `max_size:` |
| States | `loading` `disabled` `offline` `anonymous` `locked` `invited` `bot` |
| How it looks | every color and look; `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal`; `tilt` `shine` `lift` |
| Your classes | `class:` `face_class:` `status_class:` `badge_class:` `count_class:` `caption_class:` `card_class:` |
## Avatar groups

```rust
avatars!(["Ada Lovelace", "Alan Turing", "Grace Hopper"], max: 2, everyone)
avatars!([person("Maya Chen").text("Design lead").status("online"), person("Leo Park").mark("approved")], tips)
avatars!(names: likes, say: "liked this", short)
avatars!(names: team, assign, bind: who)
```

The gaps between faces are cut out, so a group looks right on any background. A person is a name, `(name, picture)`,
`(name, picture, status)` or `person(name)` with `.src()` `.text()` `.status()` `.href()` `.mark()` `.group()` `.count()`
`.level()` `.color()` `.icon()` `.art()` `.ring()` `.speaking()` `.lead()`. `art: "animal"` draws a face for everyone who
has no picture, with the same drawings as `avatar!`; `.art("bot")` changes one person and `.art("none")` keeps initials.

Everything is plain HTML and CSS and may stand in loops, except `pick` `single` `assign` `search` `removable` `sortable`
and `bind:`: those keep state, so in a loop put a component around them.

| `avatars!` | Words and settings |
| :--- | :--- |
| Who | `names:` `srcs:` `art:` `max:` `total:` `fit` `empty:` `loading` |
| The `+N` | `everyone` `expand` `more_href:` |
| Overlap and hover | `tight` `loose` `first` `last` `spread` `lift` `tips` `below` `pop` |
| Layout | `grid` `named` `list` `ranked` `tile` `orbit` `spin` `center:` `pile` `honeycomb` `cols:` `cascade` `cursors` `capsule` |
| Words next to it | `say:` `before:` `spell:` `short` `typing` `online` `text:` `progress:` `status:` `texts:` |
| Inviting | `add:` `add_href:` `onadd:` |
| Choosing people | `pick` `single` `assign` `search` `placeholder:` `most:` `bind:` `value:` |
| Changing the row | `removable` `sortable`, with undo |
| How it looks | every color, look, size and corner; `ring` `bordered` `neon` `aurora` `holo` `clay` `crystal` `sketch` `metal` |
| Telling your code | `change:` with all names, `added:` `removed:` with one |
| Forms and memory | `name:`, `remember:` for this browser, `disabled` `haptic` `sound` |

On the keyboard: arrows, Home and End move a sortable face, Delete removes it. In the list, arrows walk and Enter picks.
## Badges

```rust
badge!("New")
badge!(status: "paid")
badge!(count: unread.get(), max: 99, on: iconbtn!(icons::bell(), label: "Alerts"))
badge!(delta: 12.5)
badge!("passing", key: "build", success)
badge!("Sale", ribbon, rose, corner: "top-right")
badge!("50%", sub: "Off", burst, rose)
badge!(tag.clone(), sky, onclose: move || remove(&tag))
badge!("cargo install otttter", copy, mono)
badges!(["Rust", "WebAssembly", "Tailwind", "Docker"], max: 2, auto)
```

| For | Settings |
| --- | --- |
| Numbers | `count:` `max:` `zero` `compact` `total:` `delta:` `unit:` `invert` `prefix:` `suffix:` `still` `nudge` `announce` |
| Ready kinds | `status:` (about 200 words) `verified` `live` `new` `beta` `pro` `ai` `priority:` `rank:` `method:` `code:` `language:` `version:` `added:` `removed:` |
| Parts | `key:` `sub:` `icon:` `end:` `image:` `dot` `pulse` `loading` `progress:` `ring` `truncate:` `icon_only` `label:` |
| On something else | `on:` `corner:` `circle` `cut` `inside` |
| Shapes | `ribbon` `flag` `tab` `notch` `bookmark` `ticket` `hex` `slant` `fold` `bubble` `seal` `burst` |
| Skins and effects | `neon` `clay` `crystal` `holo` `terminal` `sketch` `metal`, `shimmer` `shine` `beam` `aurora` `sparkle` `float` `pop` |
| Doing things | `href:` `onclick:` `tip:` `close` `onclose:` `close_text:` |
| Keeps state | `copy` `copied_text:` `until:` `expires:` `soon:` `ended:` `finish:` `until_seen:` `remember:` |

A badge keeps no state, so it can sit in a loop or an `if` and works without WebAssembly. Only `copy`, `until:`, `expires:`, `until_seen:` and `remember:` do: put those in a component of their own when they are in a loop.
## Status dots

```rust
dot!(status: "online", shape, say)
dot!(status: "dnd", shape, bottom_right, on: avatar!("Ada Lovelace"))
dot!(count: unread.get(), max: 99, roll, on: iconbtn!(icons::bell(), label: "Alerts"))
dot!(services: [service("API").uptime(days).latency(42), service("Email").status("slow")], legend)
dot!("Your status", bind: status, message, timed, remember: "my-status")
```

`status:` knows 15 states and many words for them, each with its own color and shape. Everything is plain HTML and CSS,
so use as many as you like, in loops too. Only `bind:`, `online`, `clock` and `timer` keep state: put those in a
component of their own when you draw them in a loop.

| `dot!` | Words and settings |
| :--- | :--- |
| What it says | `status:` `shape` `say` `label:` `text:` `since:` `tip:` `texts:` for your language |
| A number | `count:` `max:` `zero` `roll` |
| Where it sits | `on:` a child, cut out of it, or `corner` in a `relative` box; `top_left` `bottom_right` `bottom_left` `ring`; `square` or `round` tells the shape of the child |
| Motion | `pulse` `ping` `breathe` `ripple` `heartbeat` `blink` `orbit` `radar` `scan` `spin` `typing` `wave` `bars` `glow` |
| Gauges | `signal:` with `wifi`, `battery:` with `charging`, `level:`, `latency:` with `limits:`, `trend:` with `lower`, `traffic`, `percent` |
| Work | `build:` `sync:` `steps:` |
| Health | `uptime:` with `events:` `today:` `average:`; `services:` with `service(name)`, `title:` `updated:` `legend` `open` |
| Bigger forms | `pill` `card` `banner` `island` `bar`; `href:` or `button`; skins `neon` `aurora` `clay` `crystal` `terminal`, also for `services:` |
| Live | `online` follows the visitor's connection, `clock` and `timer` count from `since:` |
| Presence picker | `bind:` `options:` `message` `messages:` `timed` `times:` `change:` `saved:` `name:` `remember:` |

## User cards

```rust
user!("Ada Lovelace", text: "Engineer")
user!("Maya Chen", handle: "maya", bio: "Designs calm tools.", profile, follow, followers: 1284)
user!("Ananya Rao", business, flip, company: "Northwind", phone: "+91 80 5550 0142")
p!["Written by ", user!("Maya Chen", hover, bio: "Designs calm tools.")]
users!([("Ada Lovelace", "Engineer"), ("Alan Turing", "Writer")], framed, search)
users!([member("Maya Chen").role("Founder"), member("Theo Hart").role("Content").under("Maya Chen")], org)
```

The face is an `avatar!`, so its photos, shapes, rings and drawn faces work here too. A plain card is only HTML and
Tailwind classes. These keep state, so in a loop or an `if` put a component around them: `follow` `connect` `invite` `wave`
`select` `pick` `copy` `edit` `mute` `block` `remove` `accounts:` `role_menu:` `menu:`, and in a set also `search`
`sort` `single` `removable` `filter:` `roles:` `show:`.

| `user!` | Words and settings |
| :--- | :--- |
| Rows | `row` `compact` `reverse` `stacked` `mini` |
| Cards | `profile` `banner` `portrait` `team` `business` with `flip`, `id`, `member`, `author`, `contact`, `quote:` |
| In running text | `hover` `mention` `on:` |
| Cover | `cover:` `cover_art:` `cover_position:` `drift` `inset` `center` |
| About the person | `text:` `handle:` `role:` `company:` `pronouns:` `bio:` `location:` `country:` `joined:` `languages:` `tags:` `badges:` `links:` `now:` |
| Numbers | `stats:` `followers:` `skills:` `match:` `rating:` `price:` `availability:` `activity:` `score:` `rank:` |
| Ready actions | `follow` `connect` `invite` `wave` `message:` `role_menu:` `accounts:` `menu:` `edit` `mute` `block` `remove` `copy` `select` `pick` |
| States | `you` `new` `invited` `open` `selected` `deactivated` `loading` `disabled` |
| Skins | `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |
| Telling your code | `bind:` `change:` `onrole:` `onsave:` `onaccept:` `ondecline:` `onremove:` `onmute:` `onblock:` `onwave:` |

| `users!` | Words and settings |
| :--- | :--- |
| Layout | `list` `grid` `cards` `portrait` `team` `table` `leaderboard` `podium` `org` `strip`, `cols:` `framed` |
| Finding | `search` `sort` `filter:` `sections:` `show:` |
| Changing | `pick` `single` `follow` `removable` with undo, `roles:` |
| Telling your code | `bind:` `change:` `removed:` `roled:` `name:` |

## Cards

```rust
card!(image: "/room.avif", title: "The evening room", text: "Warm light.", href: "/rooms/1", tilt, glare)
card!(kind: "place", images: ["/a.avif", "/b.avif"], title: "Cabin", rating: 4.96, price: "$184", per: "night", save: saved)
card!(title: "Desk lamp", image: "/lamp.avif", back: p!["A lamp, a cable and a spare bulb."])
cards!([("Fast", "Pages in 12 ms."), ("Safe", "Checked by Rust.")], focus, highlight)
cards!([carditem("Lamp").image("/lamp.avif").price("$45"), carditem("Bag").price("$140")], stack, vote)
```

A card is HTML and CSS: hover, tilt, flip, opening, picking and the galleries need no state, so it can sit in a loop or
an `if`. Only `menu:`, `compare:` without `bind:`, `modal`, and `stack`, `filter` and `sortable` of `cards!` keep state:
put those in a component of their own when you draw them in a loop or an `if`. For a full shop card use `product!`, and
`pricing!`, `feature!` or `testimonial!` for those jobs.

| `card!` | Words and settings |
| :--- | :--- |
| Words | `title:` `subtitle:` `text:` `lines:` `meta:` `tags:` `list:` `facts:` `sections:` `quote:` `code:` `price:` `was:` `per:` `rating:` `reviews:` `progress:` `author:` |
| Picture | `image:` `images:` `video:` `hover_image:` `art:` with `seed:`, `compare:`; `ratio:` `position:` `place:` `cover` `inset` `zoom` `duotone` `parallax`; `badge:` `corner:` `ribbon:` `caption:` `overlay:` |
| Shapes | `notch` with `action:`, `stub:` `tab:` `fold` `stack` `polaroid` `window` `phone` `edge:` `bar` |
| Light and motion | `tilt` `glare` `magnetic` `spotlight` `halo` `rim` `beam` `draw` `shine` `shimmer` `hover` `lift` `press` `enter:` `view` `flash:` |
| Skins | `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` `noise` `grid` `dots` |
| Doing things | `href:` `onclick:` `actions:` `menu:` `like` `save` `more:` `modal` `collapse` `back:` `flip_hover` `select` `pick:` `dismiss` `undo` `onclose:` `swipe:` |
| States | `loading` `busy` `error:` `empty` `done` `disabled` `locked:` |
| Ready kinds | `kind:` `product` `article` `event` `place` `job` `recipe` `course` `song` `file` `link` `notification` `integration` `plan` `task` |

| `cards!` | Words and settings |
| :--- | :--- |
| Shapes | `grid` `bento` `masonry` `rail` `coverflow` `fan` `marquee` `accordion` `pile` `list`, and `stack` for the swipe deck |
| Sizes | `min:` `gap:` `cols:` `row:` `tall:` `ratio:`, and `span` and `rows` on a card |
| Together | `focus` `highlight` `stagger`, rows that line up by themselves, `loose` to turn that off |
| Choosing | `select` or `pick` with `bind:`, `filter`, `sortable` with `change:` and `remember:`, `vote` with `yes:` and `no:` |

## Stats

```rust
stat!("Revenue", "$48,200", change: "+12%", hint: "vs last month")
stat!("Revenue", number: 48_200, currency: "USD", from: 43_000, area: [31, 38, 35, 44, 48])
stat!("Price", currency: "USD", scrub, periods: [metric("Day").area([182, 185, 187]), metric("Week").area([171, 180, 187])])
stat!("Quarter goal", progress: 68_400, goal: 100_000, pace: 60, currency: "USD")
stats!([("Revenue", 128_430, 114_000), ("Orders", 1_284, 1_230)], count_up)
stats!([metric("Revenue").number(128_430).money("USD").area(days), metric("Orders").number(1_284).bars(orders)], tabs)
```

A plain stat, and every stat with a `number:`, a chart or a meter, is only HTML and CSS: use as many as you like, in loops
too. `periods:` `scrub` `units:` `pin` `copy` `goal_edit` `remember:` `flash` `until:` and `stats!(…, tabs)` keep state: put
those in a component of their own when you draw them in a loop.

| `stat!` | Words and settings |
| :--- | :--- |
| The number | `number:` `format:` (`compact` `percent` `ratio` `bytes` `duration` `ms` `clock` `ordinal` `plain`) `currency:` `locale:` `decimals:` `prefix:` `suffix:` `unit:` `estimate` |
| The change | `change:` or `from:` or `delta:`, `both`, `previous:`, `inverse`; `good:` `warn:` `says:` give a word for the state |
| Motion | digits roll when `number:` changes; `count_up` `roll` `still` `flash`; `live` |
| Charts | `area:` `line:` `bars:` `steps:` `dots:` `winloss:` `candles:` `heat:` with `labels:` `compare:` `target:` `band:` `marks`; `place:` `right` `behind` `inline` `inside` |
| Meters | `ring:` `gauge:` with `zones:`, `progress:` with `goal:` `pace:`, `quota:` with `limit:`, `bullet:` with `target:`, `score:` `people:` `battery:` `thermometer:` `traffic:` |
| Parts | `segments:` `funnel:` `top:` `breakdown:` `timeline:`, `streak:` with `days:`, `a:` and `b:` with `versus`, `until:` |
| Hands on | `scrub` `periods:` `units:` `pin` `copy` `mask` `goal_edit` `remember:`; `bind:` with `select:` makes it a choice; `onrefresh:` `onretry:` `onperiod:` `ongoal:` `onpin:` |
| Around it | `tip:` `badge:` `rank:` `insight:` `updated:` `stale` `alert`, `aside:` `menu:` `footer:` `more:`; `loading:` `busy:` `error:` `empty:` |
| Shapes | `inline` `compact` `split` `hero` `tile` `ticker`, `center` `reverse` `accent` `faint`; skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |
| `stats!([…])` | `row` `grid` `bento` `strip` `marquee` `band` `table` `tabs`, `columns:` `label:` `rise` `count_up` |

`"INR"` groups in lakh and crore unless you give a `locale:`. `stats!(items: […])` is still the page section.

## Feature cards

```rust
feature!(icon: icons::zap(), title: "Fast", text: "Pages render in microseconds.")
feature!(scene: "speed", title: "Instant", text: "Point at the card.", href: "/speed", cta: "See how")
feature!(split, title: "Your words", mock: "browser", address: "example.com", demo: stat!("Saved", "1,284 h"))
features!([
    perk("Fast").scene("speed").text("At once."),
    perk("Safe").scene("secure").text("Always locked."),
    perk("Near").scene("globe").text("Close to everyone."),
], bento, highlight, title: "Everything built in")
features!(items: steps, tabs, autoplay: 6)
features!(items: story, scroll)
```

A feature is only HTML and CSS, and a plain one adds no styles of its own. Scenes hold still and wake up under the pointer;
`live` keeps them moving. Every loop stops for readers who ask for less motion.

| `feature!` | Words and settings |
| :--- | :--- |
| Words | `title:` `text:` `eyebrow:` `badge:` `status:` `soon` `number:` `shortcut:` `tip:` `points:` `stat:` with `stat_text:`, `tags:` `logos:` `quote:` with `by:`, `level:` |
| Going on | `href:` makes the whole card one link; `cta:` with `cta_href:` or `onclick:` |
| Icon | `icon:` `hover_icon:` `icon_place:` (`right` `behind`), `duotone` `ring` `orbit` `float` `draw` `blob` `beam` |
| Drawings | `scene:` (`speed` `secure` `globe` `graph` `sync` `edge` `ai` `code` `team` `deploy` `search` `notify`), `live` |
| Stage | `image:` with `alt:`, `video:` with `poster:`, `code:` `talk:` `demo:`; `mock:` (`browser` `phone` `terminal` `chat` `editor`) with `address:`, `tall:` `locked` |
| Shapes | `boxed` `center` `inline` `split` `reverse` `banner` `tile` `minimal`, `surface:` takes a variant name |
| Light and motion | `spot` `tilt` `beam` `enter:` with `view`; skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |

| `features!` | Words and settings |
| :--- | :--- |
| Shapes | `grid` `bento` `list` `alternate` `accordion` `carousel` `marquee` `timeline` `connected`, `orbit` with `hub:`, `compare` with `against:` and `.cells([…])` |
| Tabs | `tabs`, `side`, `autoplay: 6`, `bind:` `value:` `change:` |
| Story | `scroll` follows the page, `box_scroll` with `tall:` has a box of its own |
| Together | `highlight` `focus` `stagger` `lined`, `cols:` `min:` `gap:`, and `.span(…)` and `.rows(…)` on a `perk` |
| Around it | `eyebrow:` `title:` `text:` `label:` `seconds:` `backwards` `open:` `item_class:` `list_class:` |
## Pricing

```rust
pricing!("Pro", price: "$12", per: "/month", features: ["Unlimited projects", "~Single sign-on"], popular, href: "/buy")
pricing!("Pro", monthly: 12, yearly: 115, period: "Yearly", popular: "beam glow", trial: 14, href: "/buy")
plans!([("Free", 0, ["1 project"]), ("Pro", 12, ["Unlimited projects"]), ("Team", 49, ["Single sign-on"])], href: "/buy")
plans!([planned("Pro").amount(12).yearly(115).popular(), planned("Team").amount(49).yearly(470)], switch, currencies: [("EUR", 0.92, "de-DE")], compare)
plans!([planned("Team").amount(12).per_seat().volume([[1, 12], [11, 10]])], seats: 5, seat_max: 100, estimate, onorder: move |deal: Deal| buy(deal))
plans!(usage: [usage("Requests").price(0.4).each(1000).free(10_000).max(500_000).step(5000)])
```

A plain `pricing!` and a plain `plans!` are only HTML and CSS: use as many as you like, in loops too. `switch` `periods:`
`currencies:` `seats` `stepper` `pick` `estimate` `usage:` `addons:` `coupons:` `oncoupon:` `recommend:` `remember:` `name:`
`onchange:` `onorder:` and every `bind:` on `plans!` keep state: put such a set in a component of its own when you draw it in
an `if` or a loop.

| `pricing!` | Words and settings |
| :--- | :--- |
| The price | `price:` as you write it, or `amount:` with `currency:` `locale:` `decimals:`; `monthly:` `yearly:` `period:`; `was:` `per:` `from` `free` `lifetime` `custom:` `seats:` |
| Around it | `save:` `billed:` `tax:` `trial:` `note:` `reason:` `guarantee:` `ends:` `left:` `rating:` `reviews:` `pays:` |
| The list | `features:` with `"~not included"`, `"# a heading"` or `included("SSO").tip("…")`; `features_text:` `more:` `limits:` |
| Buttons | `cta:` `cta2:` or `href:` `action:` `href2:` `action2:`, `onpick:`, `select:` with `bind:` |
| Popular | `popular`, or `popular: "beam glow"` with `beam` `glow` `ribbon` `tinted` `edge` `raised`; `badge:` |
| Shapes | `wide` `split` `row` `compact` `minimal` `ticket` `receipt` `center`; skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |
| States | `current` `sold_out` `disabled` `loading` |

| `plans!` | Words and settings |
| :--- | :--- |
| Plans | `("Pro", 12)`, `("Pro", 12, ["feature"])` or `planned("Pro")` with `.amount` `.yearly` `.at` `.price_in` `.per_seat` `.volume` `.graduated` `.with_seats` `.features` `.popular` and the other words of a card |
| Paying | `switch` or `periods:`, `totals`, `currency:` or `currencies:`, `neat:`, `tax:` |
| Working it out | `seats` `stepper` `seat_min:` `seat_max:`, `usage:` with `usage(…)`, `addons:` with `addon(…)`, `coupons:` with `coupon(…)`, `oncoupon:`, `estimate` |
| Choosing | `pick` `recommend:` with `ask(…)`, `compare` or `compare:` with `spec(…)`, `differences` |
| Your code | `bind:` `bind_period:` `bind_seats:` `bind_currency:` `bind_addons:`, `onchoose:` `onchange:` `onorder:` give a `Deal`; `name:` `remember:` |
| Look | `joined` `swipe` `rise` `beam` `columns:` `item_class:` |

Coupon codes in `coupons:` can be read in the page. Check secret ones on your server with `oncoupon:`, and always work out
the amount to charge on your server.
## Testimonials

```rust
testimonial!("It shipped in a day.", name: "Maya Chen", role: "CTO, Northwind", stars: 5)
testimonial!("We shipped in a day and slept well.", hero, name: "Maya Chen", face: "beam", mark: ["in a day"], blue)
testimonial!("A much smaller bill.", case, logo: icons::flame(), company: "Brightloom", result: [("4.6x", "faster pages")])
testimonials!([("It just works.", "Maya Chen", "CTO"), ("Worth every minute.", "Theo Park")], wall)
testimonials!(items: voices, marquee, rows: 2)
testimonials!(items: voices, wall, aside, filter, search, sort)

let voices = vec![
    praise("Support answered at two in the morning.").name("Theo Park").company("Brightloom").stars(5).topic("Support"),
    praise("I stopped keeping a list of workarounds.").name("Ananya Rao").mark("stopped keeping a list").date("2026-10-21"),
];
```

A plain quote is only HTML and CSS, and so are `wall` `marquee` `carousel` `coverflow` `bento` `list` and `grid`: use them in
loops. `video:` and `audio:` on one quote, and `spotlight` `orbit` `logos` `stack` `filter` `search` `sort` on a set, keep
state: put those in a component of their own when you draw them in a loop or an `if`.

| `testimonial!` | Words and settings |
| :--- | :--- |
| Who | `name:` `role:` `company:` `logo:` `handle:` `verified`, `src:` or `face:` (a drawn face), `faceless` |
| The words | `title:` `stars:` `mark:` with `mark_style:` (`marker` `underline` `wavy` `gradient` `box` `bold`), `typed`, `lines:`, `quotes:` |
| Shapes | `hero` `split` `cover` `case` `film` `post` `bubble` `letter` `note` `stamp` `strip` `compact`, `center` `reverse` `plain` |
| Proof | `result:` `before:` `after:`, `aspects:` `pros:` `cons:` `images:` `product:` `tags:`, `date:` `source:` `href:` |
| Answers | `reply:` `reply_by:`, `like` `likes:` `helpful:` with `onlike:` `onhelpful:`, `translated:` `original:` |
| Sound and film | `video:` with `poster:`, `audio:`, `length:` |
| Looks | `lift` `featured` `ribbon:` `beam` `shine` `loading`; skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |

| `testimonials!` | Words and settings |
| :--- | :--- |
| Layouts | `wall` with `height:`, `marquee` with `rows:` `vertical` `seconds:`, `carousel` `coverflow` `bento` `list` `grid`, `spotlight` `orbit` `logos` `stack` with `autoplay` |
| The score | `summary` or `aside`; `average:` `total:` `spread:` when the quotes shown are only some of them |
| Finding | `filter` `search` `sort`; press a star bar to see only those |
| State | `bind:` holds the place (a number) or the topic (a text), `onpick:` |
## Data tables

```rust
datatable!(cols: ["Plan", "Price"], rows: [["Hobby", "$0"], ["Pro", "$12"]])
datatable!(cols: ["Order", column("Total").kind("money").total("sum")], rows: orders, sortable, search, filters, page_size: 20)
datatable!(cols: cols, rows: rows, pick, removable, actions: ["Archive"], onaction: move |job, ids| work(job, ids))
datatable!(cols: [column("Seats").kind("number").edit().max(20)], rows: team, onedit: move |row, column, new| save(row, column, new))
datatable!(cols: cols, rows: page_of(page.get()), total: 240, page: page.get(), onpage: move |to| page.set(to))
```

| For | Settings |
| --- | --- |
| Kinds, `column("Total").kind("money")` | `text` `number` `money` `percent` `bytes` `time` `change` `date` `ago` `bool` `status` `tags` `person` `link` `email` `phone` `progress` `bar` `spark` `rating` `image` `flag` `code` `copy` |
| One column | `.align()` `.width()` `.min()` `.max()` `.decimals()` `.currency()` `.locale()` `.prefix()` `.suffix()` `.icon()` `.tip()` `.tones([("New", "sky")])` `.heat()` `.strong()` `.wrap()` `.grow()` `.group("Heading")` `.total("sum")` (`avg` `min` `max` `median` `count`) `.pin("left")` `.hide()` `.unsorted()` |
| Finding | `sortable` (Shift for a second column) `sort: "-Total"` `search` `bind:` `filters` `.filter("range")` `views: [tableview("Late").filter("Status", "Late").sort("-Total")]` |
| Picking | `pick` `single` `picked: state` `name:` `actions:` `menu:` `removable` with an undo |
| Editing | `.edit()` `.choices([…])` `.needed()` or `editable` for every column; Enter keeps, Escape leaves, Tab goes on |
| Shape | `group:` `under:` `fold` `detail: \|row\| …` `cell: \|row, title\| …` `rank` `tint:` `href:` `reorder` |
| Columns | `columns` `resize` `movable` `export` `file:` `remember: "orders"` |
| Many rows | `page_size:` `sizes: [10, 50]` `more`, or `long: 420` to scroll and draw only what is in view |
| A server | `total:` `page:` `onpage:` `onsort:` `onsearch:` `onfilter:` `loading:` `error:` `retry:` |
| Looks | `striped` `bordered` `compact` `hover` `sticky` `cards` `stack` (cards on a phone) `live`; skins `terminal` `ledger` `paper` `neon` `aurora` `crystal` |

`key:` names the column that identifies a row, so picks and edits stay with it when the rows change. Cells are text; give `cell:` to draw your own.
A table with only columns, looks and rows written in place or given as `tr!` keeps no state and may sit inside an `if` or a loop.
One with `rows: a_variable` pages itself above 500 rows, so like one that sorts or searches it may not.
## Timelines

```rust
timeline!([("Order placed", "Mon 9:00"), ("Shipped", "Tue")])
timeline!(items: steps, order, done: done.get(), green)
timeline!(items: [
    milestone("First shop").on("2023-09").text("A small room in the old harbour.").icon(icons::store()),
    milestone("Shipping to 14 countries").on("2025-01"),
], grow, pop, gaps)
```

A plain list is a few classes and nothing else. One word picks another layout, and the line meets every dot at every size.

| You want | Write |
| --- | --- |
| A layout | `horizontal` `right` `center` `alternate` `rail` `compact` `cards` `order` `stepper` `snake` `story` `chapters` `career` `log` `deploy` `git` `changelog` `roadmap` `gantt` `agenda` |
| An event | `milestone("…")` with `.time` `.on` `.until` `.text` `.icon` `.by` `.avatar` `.color` `.kind` `.group` `.tags` `.image` `.href` `.amount` `.details` `.comment` `.file` `.step` `.with(node)` |
| Its state | `.done()` `.now()` `.next()` `.failed()` `.skipped()` `.progress(40)`, or `done: 2` for the whole list |
| Motion | `grow` `pop` `rise` follow the scroll, `enter` slides new events in, `flow` moves the current part of the line |
| Time | `ago` `gaps` `group_by: "day"` `today: "2026-03-05"` `format:` `lang:` |
| Long lists | `more: 5`, `page_size: 20`, `horizontal, scroll` |
| Live lists | `fresh` `filter` `search` `sortable` `pick`, `bind:` `change:` `remember:` |
| Looks | `dashed` `dotted` `gradient`, `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |

`story`, `fresh`, `filter`, `search`, `sortable`, `pick`, `bind:`, `remember:` and `page_size:` keep state, so inside an
`if` or a loop give them a component of their own.
## Description lists

```rust
facts!(rows: [["Name", "Ada Lovelace"], ["Role", "Admin"]])
facts!(bordered, title: "Customer", rows: [term("Owner", "Ananya Rao").person(), term("Value", 18_420).money("USD").was(16_100)])
facts!(sidebar, edit, undo, rows: [term("Status", "Open").status().choices(["Open", "Done"]), term("Due", "2026-12-18").date()])
facts!(receipt, title: "Corner Coffee", total: "Total", currency: "USD", rows: [("Flat white", 4.5), ("Croissant", 5.25)])
facts!(compare, differences, columns: ["Free", "Pro"], rows: [term("Seats", ["1", "10"]), term("Support", ["no", "yes"])])
```

A plain list is only HTML and Tailwind classes, and one with a layout, skins or `term(…)` values adds CSS but no state. These
keep state, so in a loop or an `if` put a component around them: `edit` `form` `undo` `search` `pin` `reorder` `copy` `flash`
`onedit:` `onsave:` `bind:` `page_size:`. The list changes its layout by its own width and never cuts a value.

| `facts!` | Words and settings |
| :--- | :--- |
| Rows | `rows:` takes arrays, pairs and `term(…)`, mixed as you like; `columns:` `pick:` `differences` for several values; `total:` `currency:` |
| Layouts | `inline` `grid` `striped` `stacked` `cards` `chips` `summary` `hero` `leaders` `receipt` `invoice` `spec` `sidebar` `compare` `table` `diff` `audit`, or `layout: "…"` |
| Editing | `edit` in place, or `form` with one Edit button; `undo`; `check:` `saving:` `failed:` `remember:` |
| Long lists | `search` `filled` `pin` `reorder` `copy` `copy_all` `fold` `more:` `page_size:` |
| Motion | `roll` `flash` `print` |
| Around it | `title:` `text:` `icon:` `actions:` `footer:` `barcode:` `put: ("Label", node)`; `loading` `error:` `empty:` `none:` |
| Shape | `end` `reverse` `dense` `bare` `labels:`; skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |
| Telling your code | `bind:` `onedit:` `onsave:` `onorder:` `onact:` `onretry:` |

| `term(label, value)` | What it adds |
| :--- | :--- |
| What the value is | `.money("USD")` `.number()` `.percent()` `.format("compact")` `.date()` `.ago()` `.status()` `.tags([…])` `.person()` `.link("…")` `.email()` `.phone()` `.place()` `.file()` `.secret()` `.code()` `.swatch()` `.flag()` `.rating()` `.of(200)` `.toggle()` |
| Around the value | `.was(before)` `.hint("…")` `.note("…")` `.tip("…")` `.unit("…")` `.icon(…)` `.color("…")` `.group("…")` `.inside([…])` `.copy()` `.action("…")` |
| How it looks | `.total()` `.rule()` `.strong()` `.muted()` `.good()` `.warn()` `.bad()` `.struck()` `.wide()` |
| How it is edited | `.choices([…])` `.long()` `.required()` `.min(0)` `.max(60)` `.step(5)` `.fixed()` `.id("…")` |

With `page_size:` the search still looks through every page. When your code changes a value, it wins over an older edit.
With `smart` a list finds emails, links, phone numbers, dates, colors and states by itself.

## Keyboard keys

```rust
keys!("⌘", "K")
keys!("mod+shift+k", mac, lg, label: "Command menu")
keys!("g then i", onpress: move || inbox())
keys!(record, bind: shortcut, label: "Search", reset: "mod+k", taken: [("mod+p", "Print")])
keys!(rows: [keyrow("Search", "mod+k").group("General").run(move || open())], search, live, dots)
keys!(board: "mac", live)
```

Keys are only HTML and Tailwind classes; a skin, `mod` or a drawn keyboard adds CSS but no state. These keep state, so in a loop
or an `if` put a component around them: `live` `record` `practice` `auto` `search` `bind:` `onpress:` `onkey:` `quiz:`.

`mod` is ⌘ on Apple computers and Ctrl on others. The style sheet chooses from the visitor's own fonts, before any code runs; the
uses that keep state ask the browser. `system: "mac"` or `"windows"` fixes it.

Shortcuts never run while someone types in a field, unless you add `typing`, and never in a password field. They do not take the
key away either: the browser's own shortcut for the same keys still works, so choose free keys. `record` warns about these.

| `keys!` | Words and settings |
| :--- | :--- |
| Keys | `"⌘", "K"`, or one text: `"mod+shift+k"`, `"g then i"`, `"ctrl+k ctrl+s"`, `"esc / q"`; `plus` `symbols` `words` `then:` `or:` |
| Skins | `mac` `mech` `crystal` `neon` `clay` `terminal` `typewriter` `metal` `pudding` `minimal` `inline`, or `skin: "…"`; `giant` `rgb` |
| One key | `wide` `width:` `top:` `bump` `icon:` `colors:` `key_class:` |
| Motion | `press` loops, `hover`, `row` moves when its row is hovered |
| Around it | `label:` `side:` `hint:` `tip:` `label_class:` |
| Shortcuts | `live` `onpress:` `typing` `hold:` `timeout:` `practice` `haptic` `sound` `disabled` |
| Recorder | `record` with `bind:` or `value:`; `reset:` `taken:` `steps:` `strict` `placeholder:` `error:` `name:` `remember:` `onchange:` |
| Cheat sheet | `rows:` of pairs, triples or `keyrow(…)`; `search` `columns:` `dots` `divided` `striped` `dense` `bare` `empty:` |
| Keyboard | `board: "mac"` `60` `65` `75` `tkl` `ansi` `iso` `numpad` `function` `gamepad` `mouse`; `layout:` `lit:` `heat:` `colors:` `notes:` `fingers` `onkey:` |
| Learning | `board:` with `practice: "text"` is a typing test; `quiz: [("Save", "mod+s")]`; `ondone:` |

`keyrow(text, keys)` takes `.group(…)` `.hint(…)` `.icon(…)` `.badge(…)` `.run(…)` `.disabled()`.
## Code snippets

```rust
snippet!("cargo add otttter-components")
snippet!(install: "otttter-ui", versions: ["2.1.0", "2.0.4"], flags: [("--force", "Download again")], remember: "tool")
snippet!("git clone {url} {folder}", blanks: [fillin("url").label("Address"), fillin("folder").optional()])
snippet!(systems: [("macOS", "brew install otttter"), ("Windows", "winget install otttter")])
snippet!(curl: webcall("https://api.example.com/v1/users").bearer("{token}").json("{\"name\": \"Mira\"}"), blanks: [fillin("token").secret()])
snippet!(steps: [("Install", "cargo install otttter", ""), ("Run", "otttter dev", "Opens at localhost:3000")])
snippet!("sk_test_51HxT0kEnAbCd", kind: "key", reveal)
## Code blocks

```rust
codeblock!(source, lang: "rust", title: "main.rs", lines, theme: "auto")
codeblock!(before: old, after: new, lang: "rust", split)
codeblock!(files: [("src/main.rs", main), ("Cargo.toml", toml)], tree, tools: ["find", "wrap", "theme", "download"])
codeblock!(lang: "rust", auto: 5, loop, steps: [("Start", "A plain number.", first), ("Make it state", "Now it moves.", second)])
codeblock!(bind: code, editable, lang: "rust", head: "editor", title: "src/main.rs", onrun: move |code| run(code), output: told.get())
codeblock!(source, lang: "rust", lines, error: 2, note: [(2, "This can stop the server.", "error")], tips: [("Result", "A value or an error.")])
codeblock!(log.join("\n"), lang: "log", head: "terminal", live, max: 12)
```

| For | Settings |
| --- | --- |
| Tabs | `install:` `convert:` `with: ["js", "cargo"]` `ways:` `systems:` `curl:` `dev` `global` `bind:` `sync:` `remember:` |
| Parts that change | `blanks:` (`fillin`) `flags:` (`cliflag`) `version:` `versions:` `shell:` |
| More commands | `steps:` `cycle:` `every:` `lines` |
| Result | `output:` `exit:` `open` `onrun:` `loading:` `done` `good:` `error:` `onretry:` |
| Values | `kind:` `"key"` `"hash"` `"uuid"` `"address"` `"coupon"` `"color"` `"link"` `"env"` `"connection"` `"text"`, `cut:` |
| Hiding | `mask:` `masked` `reveal` `uncovered` |
| Words | `label:` `hint:` `caption:` `title:` `icon:` `badge:` `href:` `link:` `copy:` `copied:` `count:` |
| Prompt | `prompt:` `user:` `path:` `branch:` `cursor` `comments` |
| Copying | `anywhere` `select` `burst` `tip` `swap` `haptic` `sound` `nocopy` `oncopy:` `onchange:` `onfill:` |
| Shapes | `block` `inline` `button` `ticket` `terminal` `hero` `wrap` |
| Skins | `beam` `neon` `aurora` `clay` `crystal` `holo` `matrix` `sketch` `metal` `paper`, and every style, color, size and corner |

Prompts, comment lines and the output of a pasted session are shown but not copied. What people type into a blank is quoted for the shell in use, so it stays plain text. The command itself is yours: never build it from what strangers typed, use a blank. A covered value is still copied in full; add `masked` to copy the dots. With `reveal` the value is in the page. A snippet with a copy button keeps state, so it cannot sit inside an `if` or a loop; with `nocopy` alone it can.
## Tree views

```rust
tree!("src\n  main.rs\n  kit\n    button.rs\nCargo.toml")
tree!(data: files, title: "storefront", edit, search, toolbar, crumbs, foot)
tree!("Backup\n  Photos\n    Lisbon.jpg", checks, checked: picked, name: "backup")
tree!(items: [twig("Guide").kids([twig("Deploy").href("/deploy").fresh()])], menu, current: "/deploy")
tree!(data: cloud, onopen: move |id: String| load(id))
```

A tree that is only shown is HTML and CSS and keeps no state. Here `files` is `state(treedata([twig("src").kids(["main.rs"])]))`,
and every move, new name and delete is written back to it. Each entry is known by its path, such as `src/main.rs`, or by the
`.id("…")` you give it.

| `tree!` | Words and settings |
| :--- | :--- |
| The data | an outline as text, `paths:` `items:` `json:` `data:` |
| Layouts | `lines` `org` `mind` `family` `cards` `menu` `diff` `steps` `numbered`, or `layout: "…"`; `vertical` turns `org` and `mind` |
| Choosing | `pick` `many` `bind:` `value:` `checks` `checked:` `opened:` `accordion` `name:` |
| Editing | `edit` for all of it, or `rename` `add` `remove` `drag`; `confirm` `strict` `check: \|name, folder\| …` |
| Finding | `search` `find:` `kinds: [("Rust", "rs")]` `sorted` `sticky` `crumbs` |
| Around it | `title:` `tools:` `toolbar` `foot` `footer:` `preview: \|id\| …` `put: (id, node)` `actions:` `height:` `tall` |
| Looks | `arrow:` `guides:` `quiet` `bare` `compact` `striped` `counts` `sizes`; skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |
| Telling your code | `onselect:` `oncheck:` `onopen:` `onmove:` `onrename:` `onadd:` `ondelete:` `onaction:` `onchange:` `onretry:` |
| Waiting | `loading` `error:` `empty:`; `twig("Photos").lazy()` with `onopen:`, then `data.fill(id, …)` or `data.fail(id, "…")` |

| `twig(name)` | What it adds |
| :--- | :--- |
| What it says | `.text("…")` `.note("…")` `.badge("…")` `.count(3)` `.size(18_420)` `.date("…")` `.tags([…])` `.tip("…")` `.git("M")` `.lines(24, 9)` |
| How it looks | `.icon(…)` `.color("…")` `.image("…")` `.person()` `.partner("…")` `.fresh()` `.muted()` `.strong()` `.marked()` `.heading()` `.done()` `.now()` |
| How it behaves | `.kids([…])` `.folder()` `.open()` `.closed()` `.lazy()` `.busy()` `.locked()` `.disabled()` `.ticked()` `.href("…")` `.id("…")` |

The keys are those of a code editor: arrows, Home, End, letters to find a name, `*` to open a level, F2, Delete, Ctrl or
Cmd with X, C, V, D, A and Z, and Alt with an arrow to move an entry. A tree that can be used this way draws only the
rows in view, so 10,000 entries stay quick. It keeps state, so in a loop or an `if` give it a component of its own.
## Lists

```rust
listing!(items: ["Fast", "Safe", "Small"], check)
listing!(checklist, edit, delete, reorder, sink, add: "Add an item", remember: "trip", items: ["Tickets", "Passport"])
listing!(inbox, search, filter, many, delete, right: [rowact("Archive").away()], onopen: move |id| open(id), items: [
    listrow("Maya Chen").person().text("Launch notes").time("9:41").kind("Work").unread(),
])
listing!(settings, onswitch: move |id, on| save(id, on), items: [listrow("Wi-Fi").icon(icons::wifi()).switch(true).group("Network")])
listing!(board, reorder, group_by: "status", onmove: move |to: ListMove| save(to), items: [listrow("Faster search").status("Doing")])
```

Rows are texts, `(title, text)`, `(icon, title, text)` or `listrow(…)`. A plain list is only HTML and Tailwind classes, and one
with a shape, skins or `listrow(…)` adds CSS but no state. These keep state, so in a loop or an `if` put a component around
them: `checklist` `board` `pick` `many` `edit` `add` `delete` `reorder` `search` `filter` `sort` `sink` `fresh` `endless` `left:`
`right:` `menu:` `bulk:` `picked:` `change:` `bind:` `remember:` `page_size:` `moves` and the callbacks except `onmore:` and `onretry:`.

| `listing!` | Words and settings |
| :--- | :--- |
| Shapes | `lined` `cards` `inset` `inbox` `feed` `chat` `contacts` `settings` `menu` `files` `music` `ranking` `checklist` `features` `pros` `cons` `steps` `definition` `horizontal` `grid` `bento` `marquee` `masonry` `stack` `toc` `board`, or `layout: "…"` |
| Bullets | `check` `numbered` `icon:` or `mark:` with `dot` `ring` `dash` `arrow` `chevron` `check` `cross` `plus` `star` `diamond` `square` `spark` `1` `01` `a` `A` `i` `I` `1.1` `circled` `outlined` `gradient` `rank` or an emoji |
| Working with rows | `edit` `add:` `delete` with undo, `reorder` by drag or arrow keys, `pick` `many` `max:` `picked:` `name:` |
| Actions | `left:` `right:` on a swipe, `menu:` per row, `bulk:` for the picked rows, each a list of `rowact("Archive")` with `.icon(…)` `.color("…")` `.away()` `.flips("unread")` |
| Finding | `search` `filter` `sort: ["Title", "Time"]` `sink` `fold` `group_by:` `notes:` |
| Long lists | `more:` `onmore:` `endless` `fresh` `page_size:` `tall:` |
| Motion | `glide` `dim` `stagger` `moves` `rail` `reverse` |
| Around it | `title:` `text:` `icon:` `level:` `label:` `actions:` `start:` `footer:` `put: ("id", node)` `current:` `cols:` `locale:`; `loading` `error:` `onretry:` `empty:` |
| Look | `divided` `striped` `dense`, every style, color, size and corner, and `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |
| Telling your code | `bind:` `change:` `ontick:` `onswitch:` `onpick:` `onedit:` `onadd:` `ondelete:` `onmove:` `onopen:` `onsearch:` `onact:` |

| `listrow(title)` | What it adds |
| :--- | :--- |
| Words | `.text("…")` `.note("…")` `.time("…")` `.value("…")` `.badge("…")` `.kind("…")` `.group("…")` `.status("…")` `.tags([…])` |
| Pictures | `.icon(…)` `.image("…")` `.avatar("…")` `.person()` `.color("…")` |
| Numbers | `.amount(9, "EUR")` `.progress(60)` `.rating(4.5)` `.count(3)` `.was(2)` |
| What it is | `.done()` `.unread()` `.pinned()` `.muted()` `.open()` `.locked()` `.fixed()` `.wide()` `.playing()` `.online()` `.opens()` `.strong()`, or `.mark("done", yes)` |
| What it does | `.switch(true)` `.href("…")` `.inside([…])` `.left([…])` `.right([…])` `.menu([…])` `.id("…")` |

Tab moves through the rows, the arrow keys go up and down, Space picks or ticks, Delete removes, F2 changes the words, and
Alt with an arrow moves a row. Swiping never stops a page from scrolling, and every swipe action is also a button.
## Image galleries

```rust
gallery!(images: ["/a.jpg", "/b.jpg", "/c.jpg"], captions: ["Lake", "Hills", "Town"])
gallery!(bento, filter, search, like, caption: "over", hover: "zoom shine", images: [
    pictured("/lake.jpg").title("Lake").size(1600, 900).tag("Water").date("2026-05-18"),
    pictured("/hills.jpg").title("Hills").size(800, 1200).tag("Land").author("Ada Lovelace"),
])
gallery!(inline, thumbs: "left", ratio: "1/1", images: [pictured("/shoe.jpg").pin(38, 62, "Foam sole")])
gallery!(select, reorder, delete, remember: "album", images: photos, ondelete: move |keys: Vec<String>| remove(keys))
gallery!(images: photos, marquee, rows: 2, still)
```

A picture opens in a viewer: swipe or flick, double click, wheel or pinch to zoom, drag to pan, pull down to close, and the
keys ← → Home End + - 0 F I G Space Escape. Give each picture its `.size(width, height)`, so nothing jumps while it loads.
A gallery keeps state, so in a loop or an `if` put a component around it; with `still` it is only HTML and CSS. A picture with
`.video()` plays in the player of `player!`: the full bar in the viewer, a small one with `inline`.

| `gallery!` | Words and settings |
| :--- | :--- |
| Layouts | `grid` `masonry` `justified` `bento` `mosaic` `carousel` `coverflow` `stack` `strip` `marquee` `accordion` `honeycomb` `polaroid` `spiral` `orbit` `collage` `parallax` `timeline` `story` `inline` `compare` `map: "…"`, or `layout: "…"` |
| Size and shape | `cols:` `min:` `gap:` `ratio:` `row:` `rows:` `width:` `show:`; `square` `wide` `tall` |
| Look | `caption:` `none under over hover slide bar card`; `hover:` `zoom tilt shine color dim lift frame reveal glow burns`; `frame:` `mat black wood gold tape`; `shapes: […]`; `stagger` `arrive`; skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `sketch` `metal` `paper` |
| Finding | `filter` `tags: […]` `search` `sort` `group:` `more:` `endless` `page_size:` |
| Changing | `select` `acts: […]` `like` `reorder` `delete` `cover` `remember: "…"` |
| Viewer | `tools: […]` `thumbs:` `ends` `autoplay` `seconds:` `share` `download` `original` `rotate` |
| Around it | `title:` `text:` `level:` `label:` `actions:` `add:` `loading` `error:` `empty:` |
| Telling your code | `bind:` `chosen:` `order:` `liked:` `tag:` `onopen:` `onlike:` `onselect:` `onorder:` `ondelete:` `oncover:` `onact:` `onmore:` `onretry:` |

| `pictured(src)` | What it adds |
| :--- | :--- |
| Words | `.title("…")` `.text("…")` `.alt("…")` `.author("…")` `.avatar("…")` `.date("2026-05-18")` `.place("…")` `.album("…")` `.tag("…")` `.likes(3)` `.badge("…")` `.price("…")` `.fact("Camera", "X-T5")` |
| Picture | `.size(1600, 900)` `.full("…")` `.blur("…")` `.focus(50, 20)` `.video("…")` `.length("0:32")` `.tint("#123")` |
| Place | `.big()` `.wide()` `.tall()` `.at(20, 40)` `.shape("arch")` `.pin(38, 62, "…")` `.href("…")` `.id("…")` |
| Colors | `lang:` or the file name in `title:`, 46 languages; `theme: "night"` and 17 more, `"auto"`, or `"mint/abyss"` for light and dark |
| Window | `head: "mac"` `"windows"` `"tab"` `"plain"` `"none"` `"terminal"` `"browser"` `"editor"`, `icon:` `badge:` `path:` `actions:` `caption:` `foot:` |
| Lines | `lines` `start:` `mark:` `add:` `remove:` `error:` `warn:` `info:` `focus:` `words:` `note:` `call:` `tips:` `links` |
| Diffs | `before:` `after:` `split` `context: 3` |
| Long code | `folds` `fold: "3-9"` `max: 12` `scroll` `sticky` `wrap` `guides` `ruler: 80` `space` |
| Many files | `files:` with `tree`, `beside:`, `sync:` `remember:`; `codefile(name, code)` sets each file's own marks |
| Steps | `steps:` with `auto:` `loop` or `scroll` |
| Editor | `editable` `bind:` `change:` `tab:` `onrun:` `run:` `running:` `output:` `exit:` `took:` |
| Buttons | `tools: ["find", "wrap", "numbers", "theme", "download", "full"]` `themes:` `pick` `nocopy` |
| Motion and skins | `live` `type` `speed:` `beam` `neon` `float` `shot`, and every style, color, size and corner |

Terminal colors in `output:` are read. A block with `files:`, `steps:`, `tools:`, `sync:`, `remember:`, `tips:`, `links`, `pick`, `pop`, `editable` or `bind:` keeps state, so it cannot sit inside an `if` or a loop; put it in its own component there.

## Video and audio players

```rust
player!("/home.mp4", title: "A walk through the house", poster: "/home.jpg",
    chapters: [("0:00", "The living room"), ("0:24", "The kitchen")],
    subtitles: [("en", "/home.en.vtt"), ("es", "/home.es.vtt")],
    quality: [("720p", "/home.mp4"), ("480p", "/home-480.mp4")],
    preview: "/frames.jpg", columns: 8, count: 48)
player!("/lesson.mp4", transcript, subtitles: "/lesson.vtt", remember: "lesson-3", cues: [
    cuecard("0:14", "Where is the desk?").choices(["By the door", "By the window"]).right(1),
])
player!(music, playlist: [playitem("/one.m4a").title("One").lyrics("/one.lrc"), playitem("/two.m4a").title("Two")])
player!("/note.m4a", voice, wave: heights)
player!("/loop.mp4", background, poster: "/loop.jpg", label: "Welcome", h1!["Rooms that feel like Sunday"])
```

The controls are drawn in Rust and CSS. Until the page runs in the browser the browser's own controls are there, so a film can
always be played. Keys: Space K ← → J L ↑ ↓ M C F T I N P < > , . 0-9 Home End PageUp PageDown, and `?` shows them all. Starting one
player stops the other, unless it has `together`. A player keeps state, so in a loop or an `if` put a component around it; with
`nocontrols`, `native` or `background` it is only HTML. Jumping needs a server that answers `Range` requests.

| `player!` | Words and settings |
| :--- | :--- |
| File | the first argument, `sources: […]` `kind:` `poster:` `quality: [("720p", "/a.mp4")]` `start:` `end:` `length:` |
| Shape and look | `square` `portrait` `classic` `ultrawide` `ratio: "5/4"`; `glass` `floating` `minimal` `neon` `cinema`; `browser` `retro` `phone`; `plain`, colors and corners; `frame_class:` `media_class:` |
| How it plays | `autoplay` `muted` `loop` `hover` `sticky` `together` `nocontrols` `native` `background` `haptic` |
| Timeline | `chapters:` `marks:` `comments:` `heat:` `preview:` with `columns:` `count:` |
| Words | `subtitles:` `lang:` `transcript` `lyrics:` `title:` `artist:` `album:` `text:` `caption:` `label:` `badge:` `logo:` `live` |
| Lists | `playlist: [playitem(…)]` `next: 5` `nonext` `shuffle` `related: [(title, link, picture)]` |
| Inside the film | `cues: [cuecard(time, title)]` with `.text()` `.image()` `.button(text, link)` `.choices([…])` `.right(1)` `.because()` `.until()` `.stops()` `.middle()` |
| Buttons | `back:` `skip:` `speeds: […]` `share:` `like` `download` `action:` `remember: "name"` |
| Sound | `audio` `compact` `voice` `podcast` `music` `vinyl` `mini` `dock`; `cover:` `wave: […]` |
| Telling your code | `bind:` `at:` `ontime:` `onseek:` `onspeed:` `onvolume:` `onchapter:` `onnext:` `onanswer:` `onlike:` `onfail:`, and every event of the media tag |
## Lightboxes

```rust
lightbox!("/lake.jpg", caption: "Lake Bled at dawn")
lightbox!("/film.mp4", poster: "/film.jpg", title: "The trip", length: "2:14")
lightbox!("/before.jpg", after: "/after.jpg", names: ("Before", "After"))
lightbox!(spin: frames, card, title: "The mug", price: "$24", cta: "Buy", href: "/buy")
p!["See ", lightbox!("/map.svg", text: "the map", deep: "/map-huge.svg", shade: "paper"), "."]
lightbox!(grid, most: 5, like, share, items: [
    boxitem("/lake.jpg").title("Lake").size(1600, 900),
    boxitem("/film.mp4").title("Film").poster("/film.jpg"),
    boxitem("").quote("Less, but better.").by("Dieter Rams"),
])
lightbox!(hidden, open: open, at: at, items: photos, onclose: move || done())
```

With only a picture, `full:`, `alt:`, `caption:`, a shape, corners, `trigger:` and classes it is plain HTML with no state. Any
other setting gives it state: in a loop or an `if` put a component around it then. It grows out of its thumbnail and back into
it; swipe or flick, double click, wheel or pinch to zoom, drag to pan, pull down to close, and the keys ← → Home End + - 0 R F I L
Space Escape.

Videos and sounds play in the player of `player!`: the full bar on the whole screen, a small one in `mini`, `card`, `sheet` and
`story`, and a card with the cover for a sound. It starts when it opens, stops when it closes, and its own keys work while it has
the focus. In a slideshow or a `story` the next one comes when it ends. A `sheet` with your own parts is as tall as they are, at
most 90% of the screen, and scrolls when they are longer.

| `lightbox!` | Words and settings |
| :--- | :--- |
| Opens | a picture, or `video:` `sound:` `web:` `pdf:` `code:` with `lang:`, `quote:` with `by:`, `after:` with `names:`, `spin: […]`, your own parts inside, or several with `items: […]` |
| Picture | `full:` `deep:` `srcset:` `sizes:` `pixels: (1600, 900)` `blur:` `tint:` `poster:` `subtitles:` `pins: [(30, 40, "…")]` |
| Opened by | the thumbnail, `trigger:`, a word with `text:`, `stack` `row` `grid` `most:`, or `hidden` |
| Thumbnail | `wide` `square` `tall` `ratio:`; `frame:` `mat polaroid black wood gold window film`; `hover:` `zoom tilt shine lift glow dim color none`; `show:` `under over hover none`; `mark:` `zoom play expand eye plus arrow images info none`; `badge:` `length:` |
| Layouts | `card` `split` `story` `mini` `sheet` `medium`, or `layout: "…"`; `side: "left"` |
| Motion | `enter:` `grow fade zoom slide flip blur curtain sheet none` |
| Behind it | `shade:` `dark light blur color glass theater paper` |
| Details | `title:` `about:` `author:` `avatar:` `date:` `place:` `price:` `tags:` `facts: [("Camera", "X100")]` `cta:` `href:`, and your own `details:` `actions:` `comments:` |
| Buttons | `zoom` `play` `rotate` `flip` `fill` `like` `share` `copy` `download` `original` `fullscreen` `info`, or `tools: […]`; `link:` is what is copied and shared |
| Moving | `autoplay` `seconds:` `ends` `dots` `thumbs: "none"` `lens` `map` `haptic` `sound` |
| Across the page | `group: "trip"` joins all of that name; `address` opens and follows `#id-3` |
| Telling your code | `open:` or `bind:`, `at:` `liked:` `onopen:` `onchange:` `onclose:` `onlike:` `focus_back:` |

| `boxitem(address)` | What it adds |
| :--- | :--- |
| Kind | known from the address, or `.video("…")` `.sound("…")` `.web("…")` `.pdf("…")` `.code("…")` `.lang("…")` `.quote("…")` `.by("…")` `.after("…")` `.names("…", "…")` `.spin([…])` `.slot()` |
| Words | `.title("…")` `.text("…")` `.alt("…")` `.author("…")` `.avatar("…")` `.date("…")` `.place("…")` `.price("…")` `.badge("…")` `.length("…")` `.tag("…")` `.tags([…])` `.fact("…", "…")` `.cta("…")` `.href("…")` `.link("…")` `.id("…")` |
| Picture | `.size(1600, 900)` `.full("…")` `.deep("…")` `.srcset("…")` `.sizes("…")` `.blur("…")` `.tint("…")` `.poster("…")` `.subtitles("…")` `.pin(38, 62, "…")` `.note("…")` |

A web page opens in a sandboxed frame. The usual security settings let any `https:` address in; an app that sends its own
`content-security-policy` must name the site in `frame-src`, and the other site must allow frames. A PDF from another `https:`
address opens in the frame too; one of your own site is offered to open or to download, because your files may not be framed.
## Kanban boards

```rust
kanban!(lanes: ["To do", "Doing", "Done"], cards: [vec!["Write docs", "Fix login"], vec!["Design"], vec![]])

kanban!(pro, title: "Sprint 12", lanes: ["Next", "Doing", "Done"], cards: [
    taskcard("Offline tickets").lane("Next").priority("high").labels(["mobile"]).people(["Ada Moss"]).due("2026-12-18"),
    taskcard("Live position").lane("Doing").steps(["Read", "Draw", "Test"], 1).points(5),
], onmove: move |step: KanbanMove| last.set(format!("{} went to {}", step.card, step.to)))
```

Drag with a mouse, hold with a finger or use the grip. Space picks a card up, the arrows move it, Space drops it and Escape puts it back. `?` shows every key.

| Part | Settings |
| --- | --- |
| Cards | `cards:` with texts or `taskcard("…")`: `id` `lane` `kind` `priority` `labels` `people` `due` `steps` `points` `blocked` `cover` `comments` `branch` `field` and more. `bind:` holds them in your state |
| Lanes | `lanes:` with texts, `("Doing", 3)` or `tasklane("…")`: `color` `icon` `limit` `strict` `from` `to` `why` `sort` `done` `folded` `locked` `tidy` |
| Tools | `pro` for all, or `search` `filter` `people` `group` `sort` `views` `add` `edit` `remove` `archive` `many` `undo` `menu` `help` `reorder` `open` `numbers` `bar` `points` |
| At the start | `group: "person"` `sort: "due"` `find:` `only:` `layout: "list"` `"lines"` `remember:` `today:` |
| Rules | `check: \|step\| …` gives back a text to refuse a move, `readonly` |
| Events | `onmove:` `onadd:` `onedit:` `ondelete:` `onarchive:` `onopen:` `onchoose:` `onlane:` `actions:` `onaction:` `onretry:` |
| Server | `saving:` and `failed:` with keys, `loading` `error:` |
| Your own parts | `put: (key, …)` `detail:` `tools:` `footer:` `title:` `text:` `empty:` |
| Size | `width:` `height:` `narrow` `wide` `tall` `map` `dense` `page_size:` |
| Looks | `glass` `neon` `aurora` `clay` `holo` `terminal` `sketch` `paper` or `skin:`, `outline` `ghost` `solid` `heads` `stripe` `lines` `quiet` `party` `fade` `haptic` `sound` |

To wait inside `onmove:`, use `timer::after`, not the `after` hook: hooks only work while the page is drawn. `lane!("Title", …)` is one column on its own and keeps no state.

## Headings

```rust
heading!("Pricing")
heading!("Ship it before lunch", hero, center, kicker: "New", mark: "before lunch", mark_look: "marker", reveal: "words", actions: [btn!("Start"), btn!("Read more", ghost)])
heading!("Build {} websites", swap: ["fast", "tiny", "safe"], swap_look: "flip", level: 1)
heading!("Projects", bar, sticky, icon: icons::folder(), count: 12, tip: "Only yours", actions: [btn!("New project")])
heading!("How it works", anchor, copy)
heading!("Otttter", level: 1, effect: "gold")
```

| For | Settings |
| --- | --- |
| Words | `level:` `kicker:` `text:` `subtitle:` `title:` `clamp: 2` `measure: 24`, and a new line where the title has `\n` |
| Layout | `hero` `page` `section` `editorial` `split` `side` `ribbon` `bar` `sticky` `reverse` `center` `line` |
| One part of the title | `mark:` one text or a list, `mark_look: "gradient"` `"marker"` `"underline"` `"circle"` `"box"` `"pill"` `"wavy"` `"serif"` `"outline"` `"color"` |
| Turning words | `swap:` `swap_look: "roll"` `"flip"` `"fade"` … `swap_every: 2.4` |
| Kicker | `kicker_look: "pill"` `"badge"` `"line"` `"lines"` `"dot"` `kicker_icon:` `kicker_href:` `kicker_tag:` |
| Whole title | `effect: "metal"` `"gold"` `"duotone"` `"neon"` `"glow"` `"shadow"` `"extrude"` `"outline"` `"glass"` `"texture"`, `fill: "/sea.avif"`, `display` `serif` `mono` |
| Entrance | `reveal: "words"` `"letters"` `"mask"` `"blur"` `"rise"` `"wave"` `"scramble"` …, started by `load`, `view` or `scroll`, `delay:` |
| Around it | `icon:` `image:` `number:` `cover:` `count:` `badge:` `tip:` `actions:` `tabs:` `crumbs:` `aside:` `back:` `back_href:` `more:` `more_href:` |
| Article facts | `by:` `face:` `date:` `minutes:` `meta:` |
| Links to itself | `anchor` shows a link, `copy` also copies the address |

The words are always in the page, whole and readable, so search engines and screen readers see them once and a browser that cannot animate shows the finished title. Only `copy` keeps state, so a heading with it cannot sit inside an `if` or a loop.

## Typography

```rust
prose!(markdown: post, theme: "article", dropcap, time)
prose!(markdown: guide, theme: "docs", toc, anchors, copy)
prose!(markdown: answer.get(), streaming: loading.get())
prose![h3!["Install"], p!["Run ", code!["cargo add"], "."], ul![li!["Fast"], li!["Small"]]]
```

| For | Settings |
| --- | --- |
| Text | `markdown:`, or plain tags inside; `level: 2` starts the headings at `h2`; `streaming` for a text that grows |
| Themes | `theme: "docs"` `"article"` `"news"` `"book"` `"notion"` `"github"` `"terminal"` `"letter"` `"academic"` `"magazine"` `"compact"` `"legal"` |
| Reading | `measure: 70` `leading: 1.8` `font: "serif"` `justify` `hyphens` `lead` `dropcap` `wide` `center` and the sizes |
| Color | any color word, `accent: "#0f766e"`, `invert` `paper` |
| Finding | `toc` `toc: "left"` `"top"` `toc_title:` `anchors` `numbered` `progress` `time` |
| Layout | `columns: 2` `breakout` `fold: 20` `more:` `less:` `focus` `striped` |
| Details | `hr: "dots"` `"stars"` `"leaf"` `"fade"` `"bold"` `"wave"`, `links: "plain"` `"marker"` `"sweep"`, `external` |
| For the reader | `controls` `remember:` `copy` |

The Markdown reader knows headings, lists, tasks, tables, code with colors, quotes, callouts (`> [!NOTE]`), footnotes, pictures, bare addresses, `==marks==` and `~~strikes~~`. It shows HTML as text and drops links that are not `http`, `https`, `mailto`, `tel` or relative, so words from a visitor are safe to show. A `not-prose` class keeps the styles of a theme away from one part. Only `controls` and `copy` keep state, so a text with one of them cannot sit inside an `if` or a loop.
## Gradient text

```rust
gradient!("Ship faster")
gradient!("Solid gold", gold, shimmer, xl)
gradient!("Your colors", colors: ["#7c3aed", "#db2777"], dark: ["#c4b5fd", "#f9a8d4"], angle: 35)
gradient!("Thinking about your question…", loading)
```

Colors are made readable on light and dark pages. `raw` keeps them as you wrote them, `vivid` gives large text the brighter ones.

| Part | Settings |
| --- | --- |
| Ready colors | `sunset` `ocean` `forest` `candy` `fire` `aurora` `galaxy` `neon` `horizon` and more, or `preset:` with the name |
| Metals | `gold` `silver` `platinum` `chrome` `steel` `bronze` `copper` `rosegold` `holo` `foil` |
| Your own | `from:` `via:` `to:` `colors:` `dark:` `image:` |
| Shape | `angle:` `down` `diagonal` `back` `radial` `conic` `mesh` `steps` `split` `whole` |
| Motion | `animate` `flow` `spin` `shimmer` `thinking` `loading` `reveal` `scroll` `hover` `pointer` `wave` `pulse`, with `slow` `fast` `seconds:` |
| Letters | `letters` `words` `outline` `stroke:` `glow` `raised` `shadow` `soft` `grain` `underline` `framed` `bold` `icon:` |

## Highlighted text

```rust
p!["Read ", highlight!("this first", felt), ", not ", highlight!("that", strike), "."]
highlight!({ text }, find: query.get(), tools, bind: at)
highlight!("recieve", fix: ["receive"], onfix: move |word| fixed.set(word))
```

A plain `highlight!("words")` is one `<mark>` tag and nothing else. Pens draw themselves over several lines when they come into view.

| Part | Settings |
| --- | --- |
| Light | the marker, `underline` `box` `pill` `code` `invert` `outline` |
| Pens | `felt` `strokes` `low` `sketch` `scribble` `strike` `double` `wavy` `dashed` `dotted` |
| Around the words | `circle` `frame` `bracket` `crossed` `arrow` |
| Looks | `spot` `glow` `neon` `tape` `gradient` `selection` |
| Meaning | `spoiler` `blur` `redact` `added` `removed` `kind:` `note:` `by:` `number:` `href:` `fix:` |
| When | `draw` `load` `hover` `still` `step:` `delay:` `seconds:` |
| Search | `find:` `whole` `exact` `count` `legend` `around:` `colors:` `at:`, `tools` with a `State<usize>` in `bind:` |
| Marks of the reader | `pen` with a `State<Vec<String>>` in `bind:` |

## Typewriters

```rust
typewriter!("Hello, world")
typewriter!(words: ["Build faster", "Build better"], before: "We ", after: ".")
typewriter!(terminal, title: "shop", lines: ["$ otttter build", "✓ Built in 1.2 s"])
typewriter!(ai, value: answer.get(), streaming: busy.get(), thinking: "Reading the docs…")
```

It types real letters over several lines and keeps the room from the start, so the page never jumps. It runs in CSS, starts when it comes into view, and shows the whole text with reduced motion. A screen reader hears each text once.

| Part | Settings |
| --- | --- |
| Rhythm | `slow` `fast` `speed:` (letters per second) `steady` `mistakes` `delay:` `hold:`, `cues` for `^900` and `^x2` in the text |
| Phrases | `words:` `before:` `after:` `loop` `once` `times:`, erased with `full` `select` or `clear` |
| Steps | letters, `words` or `lines` |
| Ways to appear | `fade` `blur` `rise` `wave` `flip` `slot` `glitch` `scramble` `decode` |
| Cursor | `bar` `thin` `block` `underscore` `solid` `smooth` `glow` `nocursor` `cursor:` `name:` and a color |
| Start and control | `load` `hover` `scroll` `playing:` `replay:` `at:` `controls` `skip` `sound` |
| Scenes | `terminal` `code` `chat` `search` with `lines:` `title:` `lang:` `label:` |
| Streams | `ai` `value:` `streaming:` `thinking:` |
| Events | `onstart:` `onend:` `onloop:` `ontype:` `onword:`, not with `value:` |
## Marquees

```rust
marquee!(badge!("Fast"), badge!("Typed"), badge!("Small"), fade, pause)
marquee!(photos, tilt, columns: 4, fade)
marquee!(text: ["Design", "Build", "Ship"], band)
marquee!(live: "Live", quotes: [["OTT", "128.40", "+2.4%"]], ticker, control)
marquee!(cards, drag, arrows, rate: pace.get(), bind: playing)
```

It copies its items until the widest box is full, so there is never a gap. Screen readers and the Tab key meet each item once.

| Part | Settings |
| --- | --- |
| Shapes | a row, `up` `down` with `height:`, `rows:` `columns:`, `tilt` `recede` `skew` `diagonal` `cross` `wave` `arc` `bowl` `focus` `ring` `circle` with `angle:` `slot:` `hub:` |
| Words | `text:` `news:` `quotes:` `band` `filled` `ticker` `live:` `lines` `between:` |
| Speed | `slow` `fast` `speed:` `seconds:` `rate:` `reverse` `alternate` `once` `times:` `delay:` `steps` `hold:` `scroll` |
| Control | `pause` `slower` `faster` `control` `pause_text:` `bind:` `playing:` `drag` `arrows` `onloop:` |
| Looks | `fade` `edges:` `edge:` `soften` `soft` `solid` `gradient` `glass` `outline` `lift` `dim` `gray` `gap:` |

Only `drag` and `arrows` keep state. When you add an item while it moves, the row takes its new length at once and shifts once. With reduced motion it stands still and scrolls by hand.

## Images

```rust
photo!("/team.jpg", alt: "Our team")
photo!("/hero.jpg", alt: "Mountains", video, over, title: "The Alps", caption: "In May", priority)
photo!("/shoes.jpg", alt: "Shoes", tile, swap: "/side.jpg", href: "/shoes", badge: "New", like)
photo!("/room.jpg", alt: "A room", before: "/old.jpg", sides: ["Old", "New"])
photo!("/lake.jpg", alt: "A lake", blur: "LIEy9y~pxtxtc7OmRiIo-.?GWVM|", retry)
```

| Part | Settings |
| --- | --- |
| Loading | `eager` `priority` `blur:` (a blur hash, a thumb hash, a color or a tiny picture) `skeleton` `fade` `retry` `fallback:` `broken:` `avif:` `webp:` `phone:` `dark:` `srcset:` `sizes:` `double:` |
| Shape | `tile` `video` `wide` `portrait` `ratio:` `focus:` `contain` `width:` `height:` |
| Masks | `circle` `squircle` `blob` `arch` `hexagon` `heart` `star` `ticket` `torn` `diamond` `brush` `cut` or `mask:` |
| Frames | `polaroid` `framed` `stamp` `postcard` `filmstrip` `stack` `tape` `clip` `laptop` `browser` `tablet` `watch` or `frame: "phone"` |
| Filters | `sepia` `duotone` `vintage` `noir` `vivid` `night` or `filter:`, `grain` `vignette` `scrim`, `hover:` |
| Depth and motion | `tilt` `aurora` `reflect` `cast` `drift` `parallax` `reveal:` `film:` `zoom` |
| Words | `caption:` `title:` `by:` `date:` `spot:` `price:` `tags:` `fig:` with `over` `peek` `slide` `side` `tooltip` |
| On the picture | `pins:` `badge:` `credit:` `play` `like` `save` `describe` `href:` `swap:` `before:` `lens` `pan` |

A missing picture shows its `alt:` words. Only `skeleton` `fade` `retry` `fallback:` `before:` `lens` and `pan` keep state, so put such a picture in a component of its own when it sits inside an `if` or a loop. For full screen, give the picture to `lightbox!` as its `trigger:`.
## Quotes

```rust
quote!("Simple beats clever.", by: "Ada Moreno", role: "Mathematician")
quote!("The best tools leave you alone with the work.", hero, aurora, live, mark: "alone with the work", enter: "words")
quote!("We deleted half of it and nobody wrote in.", pull, by: "Noor Haddad")
quote!("One line,\nand the next.", verse, numbered, title: "Last Ferry")
quote!(thread: [(0, "Mara", "09:12", "Thursday?"), (1, "Idris", "09:20", "Thursday works.")], card)
quote!(items: [("Fast to learn.", "Maya Chen", "CTO"), ("Fast to run.", "Leo Park", "Engineer")], auto, card, center)
```

A quote is a real `<figure>` with `<blockquote>`, `<figcaption>` and `<cite>`. A plain one is only HTML with classes. The
drawn ones add a small `<style>` with just the rules they need. `copy` `share` and `speak` keep state: put those in a
component of their own when you draw them in a loop or an `if`.

| `quote!` | Words and settings |
| :--- | :--- |
| Who and where | `by:` `role:` `avatar:` `cite:`, `source:` `href:` `exact`, `date:` `place:` `page:`, `title:` `topic:` `logo:` `tags:` |
| Kinds | `pull` with `left`, `hero` with `full`, `callout`, `epigraph`, `verse` with `numbered`, `book` with `cover:`, `post`, `letter`, `remark`, `definition` with `spoken:` `sort:`, `stat` with `number:`, `legal` and `scripture` with `chapter:` `first:` |
| Several voices | `dialogue:` `interview:`, `thread:` with `closed`, `items:` with `auto` `every:` `label:` |
| Languages | `lang:` sets direction, marks and dates; `translation:` `translation_lang:` with `switch` |
| Marks and edges | `marks:` (`big` `giant` `hung` `pair` `drawn` `corner` `badge` `none`), `bar:` (`solid` `gradient` `dashed` `dotted` `double` `beam` `brush` `glow` `none`) |
| Words | `mark:` with `mark_style:` (`marker` `underline` `wavy` `circle` `box` `gradient` `serif` `bold`), `font:` (`serif` `sans` `mono` `hand`), `dropcap`, `signature:` `sign_path:`, `fold:` |
| Pictures and paper | `image:` behind, `photo:` beside, `alt:`; `paper` `tape` `sticky` `chalk` `film` `neon` `aurora` with `live`, `tilt` |
| Motion | `enter:` (`words` `light` `lines` `rise` `blur` `wipe` `focus`) |
| Buttons | `copy` `share` `speak` `like` `likes:` `save`, `onlike:` `onsave:` |

## Dividers

```rust
divider!()
divider!("or", wave, sky)
divider!(ornament: "leaf", emerald, draw)
divider!(date: "2026-12-25", pill, sticky)
divider!("4 older replies", body: [p!["The first reply."]])
divider!("or", between: [p!["Sign in with a passkey."], p!["Or use your email."]])
divider!(shape: "wave", from: "violet", to: "white / #0c0a09", layers: 3, live)
```

A plain divider is an `<hr>` or a small row with classes and no `<style>`. The drawn ones have no state and add a small
`<style>` with just the rules they need. `from:` `to:` and `page:` take a color name (the same as `bg-violet-600`), a
code such as `#0f766e` or `oklch(…)`, or a pair for light and dark.

| `divider!` | Words and settings |
| :--- | :--- |
| Lines | `dashed` `dotted` `double` `groove` `inset` `hairline` `gradient` `glow` `crease`, `thick` `strong` `thickness:`, `fade` or `fade:` (`start` `end`) |
| Patterns | `wave` `zigzag` `scallop` `rope` `stitch` `dots` `diamonds` `stars` `cross` `chevrons` `film` `ruler` `barcode` `pulse` `brush` `sketch`, `height:` |
| Ornaments | `ornament:` (`flourish` `leaf` `vine` `braid` `deco` `star` `wings` `scroll` `sun` `asterism`) |
| Paper | `ticket` with `out:` `page:`, `cut` |
| Motion | `beam` `flow` `draw` |
| Length and space | `short` `middle` `bleed`, `above:` `below:`, `xs` to `xl` |
| Label | `start` `end` `over` `under`, `pill` `box` `badge`, `icon:` `count:`, `start_text:` `end_text:` |
| Chat | `date:` `today:` `lang:`, `unread`, `sticky` with `top:` |
| Sections | `body:` with `open` `name:`, `between:`, `value:` with `label:`, `reading` |
| Upright | `vertical`, `auto` (upright from 640 pixels), `upright` for the text |
| Section shapes | `shape:` (`wave` `curve` `tilt` `steps` `valley` `peaks` `clouds` `torn` `drips` `arrow`), `from:` `to:` `layers:` `height:` `live` `up` `flip` |

## Banners

```rust
banner!("Version 2 is out", label: "New", href: "/blog", violet, above: "site-bar", close)
banner!("Winter sale ends in", kind: "sale", until: "2027-01-01 00:00", after: "The sale is over.", cta: "Shop now", cta_href: "/sale")
banner!(items: ["Free returns for 60 days", ("Meet us in Lisbon", "/lisbon")], arrows, ink)
banner!(cookies: [cookiegroup("Needed").always(), cookiegroup("Statistics")], again: "Cookies", onchoose: |choice| load(choice.has("Statistics")))
banner!("The keynote starts at nine.", island, kind: "live", title: "Launch day", count: 1284, count_text: "watching")
banner!(kind: "newsletter", field: "you@example.com", onsend: |address| join(address))
banner!("The help center has moved", soft, remember: "help")
banner!(offline)
banners!(sticky, banner!("One"), banner!("Two", close))
```

A plain banner is one row with classes and no `<style>`. `close`, `open:`, `marquee`, meters, skins, art and every place
work without state. `until:` `from:` `time:` `wait:` `items:` `cookies:` `remember:` `code:` `field:` `rate:` `island`
`fold` `hides` `offline` and `bind:` keep state, so such a banner inside an `if` or a loop needs a component of its own.

| `banner!` | Words and settings |
| :--- | :--- |
| Words | `label:` `title:` `text:` `short:` (phones), `href:` `link:` `whole`, `icon:` `avatar:` `image:` `alt:` |
| Usual words | `kind:` (`announcement` `launch` `sale` `shipping` `maintenance` `incident` `resolved` `update` `offline` `online` `draft` `preview` `staging` `production` `viewas` `trial` `billing` `live` `event` `survey` `email` `newsletter` `region` `app` `cookies` `security` `stars` `hiring`) |
| Buttons | `cta:` `cta_href:` `onaction:`, `cta2:` `cta2_href:` `onsecond:`, `action:`, `state:` (`busy` `done` `failed`), `wait:`, `more:` `more_text:` |
| Closing | `close` `noclose` `open:` `time:`, `remember:` with `version:` `days:`, `again:`, `fold` `mini:`, `onopen:` `onclose:` |
| Time | `from:` `until:` `after:` `gone` `ondone:`, `clock:` (`plain` `boxes` `flip` `colon` `big`), `units:` |
| Many messages | `items:` (`bannerline("…").icon(…)`), `every:` `arrows` `nodots` `paused` `onturn:`, `marquee` `speed:` `reverse` |
| Asking | `cookies:` `onchoose:` `accept:` `reject:` `settings:` `save:` `always:`, `field:` `bad:` `onsend:`, `rate:` (`faces` `thumbs` `stars` `"0-10"` or your words) `ends:` `onrate:`, `thanks:` |
| Extras | `code:` `copied:`, `value:` `max:`, `count:` `count_text:`, `rating:` |
| Places | in the page, `sticky` `bottom` `over` `float` `island` `card` `corner` `side` `tab` `notch` `ribbon` `inline`, with `top` `left` `right` `under:` `hides` `start` `split` `enter` |
| Your fixed bar | `above: "id"` moves it down by the height of the banner and up again, in CSS alone |
| Looks | every style, color, size and corner, `color: "#0f766e"` `colors:`, `aurora` `neon` `clay` `crystal` `holo` `terminal` `paper` `metal`, `art:` (`mesh` `grid` `dots` `stripes` `rays` `waves` `sparks`) `moving`, `photo:` `video:` `poster:`, `noise` `shine` `beam` `confetti` |
| Your words | `says: [("Dismiss", "Schließen")]` for everything it says by itself, `name:` `close_text:` |
| Classes | `class:` `text_class:` `label_class:` `title_class:` `link_class:` `cta_class:` `icon_class:` `clock_class:` `panel_class:` `close_class:` |

`until: "2027-01-01 00:00"` is the clock of the person who looks; add `Z` or `+02:00` for one moment all over the world.
Cookie answers live in the browser: load nothing that needs consent before `onchoose:` says yes. It is called with the
kept answer on every visit, and people are asked again when you add a purpose or after 180 days (`days:`).
## Toasts

```rust
toaster!()
toasts!().good("Changes saved")
toasts!().undo("File deleted", move || files.up())
let sending = toasts!().busy("Sending invoice");
sending.done("Invoice sent").text("Ada Reyes has it now.");
sending.fail("Invoice not sent").action("Try again", move || send());
toasts!().key("net").warn("You are offline").stay();
toast!("Saved!", success, text: "Your changes are live.", trigger: btn!("Save", primary))
```

Put one `toaster!()` into a component of your layout. `toasts!()` then works from every page and component, and a toast
lives on when the visitor moves to another page. A plain `toast!` is only HTML with classes: no `<style>`, no state. The
drawn ones and `toaster!` add a small `<style>` with just the rules they need.

| Part | Words and settings |
| :--- | :--- |
| Call | `toasts!()` or `toasts!("chat")`, then `.good` `.bad` `.warn` `.info` `.say` `.busy` `.undo(title, what)` `.kind(name, title)`, before it `.key("net")` |
| Turn into | `.done` `.fail` `.warn` `.busy` `.settle(result)` `.turn_to(kind, title)` `.update(title)` |
| Say more | `.text` `.icon` `.look` `.color` `.time` `.stay` `.badge` `.from` `.stamp` `.avatar` `.image` `.amount` `.date` `.copy` `.row` |
| Progress | `.progress(64)` `.step(2, 4)` `.files([(name, size, 64)])`, below zero is failed |
| Ask | `.action(name, what)` `.undo(what)` `.link(name, address)` `.choices([…], what)` `.reply(hint, what)` |
| Listen | `.then(what)` `.onclose(what)` `.open()` `.close()` |
| All of them | `.clear()` `.count()` `.past()` `.recall()` `.forget()` `.pick(id)` |
| `toaster!` | `top` `bottom` `left` `right` `center`, `list` `one` `island` `strip`, `max:` `time:` `width:` `gap:` `edge:`, `line` `ring` `border`, `hotkey:` `remember:` `past:` `draw:` `queue:` `name:` `lang:` `words:` `looks:`, `haptic` `sound` `noclose`, `inline` `framed` `height:` `quiet` |
| `toast!` | `text:` `trigger:` `open:` `time:` `action:` `icon:` `plain`, and as props `badge:` `from:` `stamp:` `avatar:` `image:` `amount:` `date:` `progress:` `steps:` `files:` `rows:` |
| Looks | `soft` `solid` `gradient` `outline` `glass` `rim` `aurora` `neon` `clay` `crystal` `holo` `terminal` `paper` `metal`, `pill` `compact` `roomy` `size:` `radius:` `color:` |
| Layouts | `chat` `call` `music` `achievement` `update`, and `.look("ask")` for a question with wide buttons |

`.then` runs when a toast is gone and was not undone, but not when the visitor leaves the page first: do the work at once
and let `undo` bring it back. Buttons of a page the visitor left are taken away; keep them by making the call in the
layout. Inside a native `<dialog>` put a second `toaster!()`.
## Progress bars

```rust
progressbar!(value: 60)
progressbar!(value: 3, max: 5, label: "Uploading", show, success)
progressbar!(value: sent, max: 86_000_000, unit: "bytes", label: "coast-trip.mov", show: "percent of", eta,
    state: how, onpause: pause, onresume: resume, oncancel: cancel, onretry: retry, error: "The connection was lost.")
progressbar!(busy: total.is_none(), value: done, motion: "comet", label: "Counting files")
progressbar!(max: 128, unit: "GB", parts: [("Photos", 46, "blue"), ("Apps", 28, "violet")], rest: "Free")
progressbar!(step: 1, value: 60, stages: [("Build", "42 s"), ("Test", "1 min"), ("Deploy", "")])
progressbar!(value: points, zones: [(30, "red", "Weak"), (60, "amber", "Fair"), (100, "emerald", "Strong")], segments: 4)
progressbar!(time: 30, label: "Send the code again in", onend: move || again.set(true))
progressbar!(top, scroll)
```

A plain bar is two elements and no style sheet. The number and the bar always show the same value, also while they move, and 99.6% never says 100%.

| For | Settings |
| --- | --- |
| Value | `value:` `min:` `max:` `bind:` `from:` `before:` `buffer:` `over`; `None` means not known yet |
| Words | `label:` `text:` `note:` `show:` (`percent` `value` `of` `left` `change` `none`), `unit:` `currency:` `locale:` `decimals:` |
| State | `state:` or a bare word: `waiting` `busy` `paused` `failed` `done`; `error:` `finish` `confetti` `done_color:` `ondone:` |
| Buttons | `onpause:` `onresume:` `oncancel:` `onretry:`, each shown only when it makes sense |
| Time | `eta` (measured) or `eta: 90`, `speed:`, `time:` `until:` `rise` `hold` `onend:` |
| Not known yet | `indeterminate`, `busy:` with `motion:` (`duo` `slide` `comet` `pulse` `breathe` `dots` `scan` `zebra` `wave`), `optimistic` `guess:` |
| Where the words go | `inside` `bubble` `beside` `below`, `icon:` `rider:` `aside:` |
| In pieces | `segments:` `dots:` `ticks:` `gap:` `signal` `battery` `pixels`, `parts:` `rest:`, `rows:` `poll`, `stages:` `step:` |
| Goals | `goal:` `goal_text:` `marks:` `level:` |
| Shapes | `tube` `liquid` `wavy` `slanted` `hatch` `vertical` `tall:` `height:` `reverse` `top` `scroll` `card` |
| Color | every color name, `color: "#0f766e"`, `colors:` (your own or `sunset` `ocean` `aurora` `candy` `fire` `mint` `traffic` `heat` `rainbow`), `zones:` `bands` `shift` |
| Looks | every style of a button, and the skins `neon` `aurora` `clay` `crystal` `holo` `terminal` `paper` `metal` |
| Motion | `live` `striped` `animated` `grow` `still` `glide: 0.6` `curve: "spring"` |
| Your classes | `track_class:` `bar_class:` `label_class:` `value_class:` `head_class:` `foot_class:` `rail_class:` |
| Your language | `waiting_text:` `paused_text:` `failed_text:` `done_text:` `left_text:` `of_text:` `pause_text:` `resume_text:` `cancel_text:` `retry_text:` |

For your own CSS, set these on the bar, such as `class: "[--pg-h:18px]"`: `--pg-h` (thickness), `--pg-r` (corners), `--pg-g` (glide time), `--pg-e` (glide curve), `--pg-gap` (space between pieces).

## Circular progress

```rust
gauge!(value: 72)
gauge!(value: 42, label: "CPU", lg, thick)
gauge!(label: "Today", legend, beside, rings: [
    ("Move", moved, "rose", icons::arrow_right()),
    ("Stand", stood, "cyan", icons::arrow_up()),
])
gauge!(value: speed, max: 240, speedometer, unit: "km/h", class: "w-56")
gauge!(value: 712, min: 300, max: 850, half, bands, needle: "dot", zones: [(580, "red", "Poor"), (850, "green", "Good")])
gauge!(time: 25 * 60, controls, label: "Focus", onend: move || rest.set(true))
gauge!(value: sent, square, btn!("Uploading"))
gauge!(value: level, liquid, sky, label: "Water")
gauge!(max: 128, unit: "GB", legend, parts: [("Photos", 46, "blue"), ("Apps", 28, "violet")], rest: "Free")
```

A plain ring is one small picture and no style sheet. The round ends lie inside the share, so 97% still shows a gap, and 99.6% never says 100%. The size of the words is worked out from their letters and the room in the ring, so they never touch it.

| For | Settings |
| --- | --- |
| Value | `value:` `min:` `max:` `bind:` `before:` `buffer:` `target:` `over`; `None` means not known yet |
| Middle | `label:` `text:` `above:` `caption:` `icon:` `trend:` `show:` (`percent` `value` `of` `left` `change` `none`), `unit:` `currency:` `locale:` `decimals:`, `bare`, or anything you put inside |
| Shape of the ring | `half` `arc:` `gap:` `start:` `reverse` `thin` `thick` `stroke:` `flat` `ends` |
| Several | `rings:` (name, value, color, icon), `bars`, `parts:` `rest:`, `legend` `beside` |
| In pieces | `segments:` `dots:` `ticks:` `petals:` `space:` |
| Gauges | `speedometer` `needle:` (`classic` `line` `arrow` `dot` `none`), `numbers`, `zones:` `bands` `score` |
| Other forms | `pie` `liquid` `sphere` `thermo` `compass` `sound` `battery`, `square` `squircle` round what you put inside |
| State | `state:` or a bare word: `waiting` `busy` `paused` `failed` `done`; `finish` `confetti` `done_color:` `ondone:` |
| Not known yet | `busy:` with `motion:` (`spin` `comet` `orbit` `chase` `pulse` `radar`) |
| Time | `time:` `until:` `rise` `controls` `hold` `onend:` |
| Color and looks | the same as a progress bar |
| Motion | `live` `striped` `grow` `still` `glide: 0.6` `curve: "spring"` |
| Your classes | `arc_class:` `track_class:` `text_class:` `label_class:` `middle_class:` `caption_class:` `needle_class:` `dial_class:` |
| Your language | `waiting_text:` `paused_text:` `failed_text:` `done_text:` `left_text:` `of_text:` `target_text:` `start_text:` `pause_text:` `reset_text:` |

For your own CSS, set these on the ring, such as `class: "[--gg-g:.4s]"`: `--gg-g` (glide time), `--gg-e` (glide curve), `--gg-groove` (color of the empty ring), `--gg-dim` (color of the small words), `--gg-p` (the paper behind marks and the needle's hub).
## Alerts

```rust
alert!("Saved", success, text: "Your changes are live.")
alert!("Payment failed", danger, text: "The card was refused.", cta: "Try again", onaction: move || pay(), close)
alert!("Uploading", state: step, text: "Two of three files.", progress: 66)
alert!("Project deleted", close, undo: 8, onundo: move || restore())
alert!("Delete the shop", danger, confirm: "shop", text: "Type {word} to go on.", cta: "Delete")
alert!("Sale ends in {left}", until: "2h 30m", after: "The sale is over", violet, beam)
alert!(items: [alertitem("Build failed").danger(), alertitem("Two reviews wait").cta("Open")])
```

An alert is about a moment: something happened. `success` `info` and `neutral` wait their turn in a screen reader,
`warning` and `danger` are read at once. Plain ones are only HTML with classes, and `close` needs no state. `time` `until`
`ago` `remember` `snooze` `confirm` `retry_in` `undo` `copy` `items` and `offline` keep state: put those in a component of
their own when you draw them in a loop or an `if`.

| `alert!` | Words and settings |
| :--- | :--- |
| Kinds | `success` `info` `warning` `danger` `neutral` `tip` `important` `caution` `discovery` `ai`, any color word, `color:` for your own, `state:` (`loading` `success` `danger`) |
| Buttons | `cta:` `onaction:` `href:` `busy:`, `cta2:` `onsecond:` `href2:`, `more:` `link:`, `action:` for your own |
| Closing | `close` `noclose` `open:` `onclose:` `focus_next:`, `undo:` `onundo:`, `snooze:`, `remember:` with `choice`, `time:` with `burn:` |
| Waiting | `until:` with `{left}` and `after:`, `retry_in:` `tries:` `onretry:`, `offline`, `confirm:` with `{word}` |
| Words | `source:` `badge:` `count:` `stamp:` `ago:` `quote:` `was:` `now:` `code:` `copy` `details:` `points:` `steps:` `step:` `facts:` `progress:` `people:` `footer:` |
| Sign and picture | `icon:` `mark:` (`tile` `ring` `pulse` `drawn` `duotone` `line` `none`), `plain`, `by:` `avatar:`, `image:`, `art:` (`card` `map` `update` `offline` `shield` `storage` `mail` `time`) |
| Layout | `line` `compact` `stacked` `center` `split` `card` `side` `top` `edge` `inline` `float` `corner` |
| Looks | `soft` `solid` `outline` `dashed` `gradient` `glass` `glow`, `neon` `aurora` `clay` `crystal` `holo` `terminal` `paper` `metal`, `beam` `shake` `nudge:` |
| Many | `items:` with `list` or `given`, `onpick:` `ondrop:` |
| For everybody | `quiet` `label:` `level:` `lang:` (15 languages), `still` |

## Callouts

```rust
callout!("Note", text: "Pages run on the server first.")
callout!(tip, text: "Hold `Shift` to pick **more than one**.")
callout!("Before you go live", todo, checks: ["[x] Buy the domain", "Read every page"], remember: "go-live")
callout!("Writing a button", summary, dos: ["Save changes"], donts: ["OK"])
callout!(term: "Half-life", spoken: "/ˈhɑːf laɪf/", formula: "N(t) = N_0 * (1 // 2)^{t // T}")
callout!("Why twelve?", margin, info, text: "Twelve can be shared by two, three, four and six.")
callout!("Show the answer", example, closed, text: "It is 42, of course.")
```

A callout is about reading: a part of the text that stands out. It has `role="note"` and never interrupts. Checklists,
folds, votes and numbers work with HTML and CSS alone. Only `copy` and `remember:` keep state: put a callout with one of
them in a component of its own when you draw it in a loop or an `if`.

| `callout!` | Words and settings |
| :--- | :--- |
| Kinds | `note` `tip` `important` `caution` `question` `example` `quote` `bug` `todo` `experiment` `deprecated` `new` `since` `security` `performance` `accessibility` `ai` `summary` `discovery`, with their own title in 15 languages (`lang:`), `named` `name:` |
| Color and bar | any color word, `tint:` for your own, `bar:` (`solid` `gradient` `dashed` `dotted` `double` `none`), `drawn` |
| Layout | `card` `tab` `corner` `big` `spot` `margin` `left` `right` |
| Looks | `outline` `solid` `gradient` `raised` `dashed` `glass` `glow`, `paper` `tape` `sticky` `terminal` `blueprint` `chalk` `handwritten` `neon` `aurora` `crystal` `holo` `clay` `metal` |
| Lists | `points:` with `columns`, `steps:`, `checks:` with `oncheck:` and `remember:`, `dos:` `donts:`, `compare:`, `see:` |
| Content | `code:` `code_lang:` `copy`, `term:` `spoken:`, `formula:`, `image:` `alt:` `caption:` `media:`, `by:` `role:` `avatar:`, `link:` `more:`, `footer:` |
| Around it | `badge:` `since:` `stamp:`, `numbered` `number:` `back:`, `anchor:`, `fold` `closed`, `helpful` `vote:` `thanks:` `onvote:`, `level:` |
## Error summaries

```rust
errors!(items: [["Type your email", "email"]])
errors!("There is a problem", live, items: problems)
errors!("Almost there", live, focus, form: [("Name", "name", name), ("Email", "email", email)])
errors!("Three answers are needed", native, items: [["Type your town", "town"]])
errors!("We can fix these for you", live, fix_all, items: [
    tofix("Email", "Did you mean gmail.com?").field("email").value(email.get()).fix("Use maya@gmail.com", move || email.set("maya@gmail.com")),
])
errors!("The server found a problem", json: answer, request: "req_8f2c", onretry: move || send())
errors!("guests.csv was not imported", table, search, copy, save: "errors.csv", max: 6, items: found)
```

Each item is the message and the `id` of its field. A press goes to that field, clear of any fixed bar, puts the cursor in
it and shows a ring around it. With no items the box is hidden, so it needs no `if`. Like every component with a state,
`live` keeps its place among the hooks: leave it out of an `if` or a `match` and give it an empty list.

A plain box has no state and is an alert. With `live` it is a group that ticks off each fixed row, counts down, and ends with
"All good". Done rows fold away only when nobody types and the mouse is not over the list, so nothing moves under your
hands. `native` does the ticking with the browser's own checks and only CSS. The value of a password field is never shown,
copied or saved, `form:` and `json:` hold back card and account numbers too, and `.secret()` hides any other.

| `errors!` | Words and settings |
| :--- | :--- |
| A row | `tofix(name, text)` with `.field` `.how` `.value` `.fix` `.kind` `.icon` `.warn` `.hint` `.skippable` `.step` `.section` `.row` `.column` `.file` `.code` `.times` `.rules` `.sides` `.more` `.busy` `.secret` |
| Rows from | `items:`, `form:` (fields of `otttter::hooks::field`), `json:` with `names:` `prefix:` |
| While fixing | `live` `native` `walk` (F8, `keys:`) `focus` `tries:` `linger:` `still` `quiet` `haptic` `sound` |
| Steps and tabs | `at:` (a `State` of the step you show), `group` |
| Server | `request:` `wait:` `onretry:` `offline` `loading` |
| Long lists | `table` `search` `copy` `save:` `alike` `max:` `fold` `folded` `close` |
| Layouts | `line` `inline` `banner` `rail` `card` `table` `terminal` `float` `sheet`, or `layout:`; `inside` `center` |
| Skins | `neon` `aurora` `clay` `crystal` `holo` `paper` `metal`, and every look and color |
| Calls | `onjump:` `onfix:` `onclear:` `onsend:` `onretry:` `onskip:` `onkeep:`, `bind:` or `remember:` for kept warnings |
| Words | `lang:` (14 languages), `say:` `text:` `done:` `done_text:` `send:` |
| Classes | `head_class:` `title_class:` `text_class:` `list_class:` `item_class:` `mark_class:` `foot_class:` `bar_class:` |

## Spinners

A spinner is a small sign that something is on its way. It takes the color and the size of the text around it.

```rust
spinner!()
spinner!(dots, primary, label: "Loading posts")
p!["Checking the address ", spinner!(inline)]
spinner!(sparkle, violet, shimmer, words: ["Reading 4 files", "Comparing prices", "Writing"])

let deploy = state(String::from("run"));
spinner!(state: deploy.get(), vivid, label: "Deploy", done_text: "Live", failed_text: "It stopped")
spinner!(value: 64, blue, lg)

let saving = state(false);
btn!(primary, spinner!(busy: saving.get(), "Save changes"))
```

- 47 forms, each one a word or a text for `form:`: `ring arc dual orbit comet segments petals ripple pulse radar dots typing chase cradle grid swap bars wave equalizer cube flip fold square triangle pixel stack morph bloom orb globe liquid heart ball infinity helix atom clock hourglass gears plane sparkle signal search download upload ascii braille`.
- `state:` is `busy`, `run`, `done`, `failed`, `paused` or `waiting`. The ring closes and draws its tick or cross in its own place. `value:` shows a known part.
- With content inside, `busy:` swaps the content for the sign and keeps the width.
- `icon:` or `src:` with `motion:` (`spin beat float swing breathe flip bounce draw`) turns your own logo into a spinner, `ringed` puts a ring round it.
- `delay: 400` never shows it for fast answers. `slow fast calm every: steps: reverse curve:` change the motion, `px: stroke: thick thin flat bare` the line.
- `below top left inside` place the label, `ellipsis shimmer elapsed words:` make it live.
- Colors: any color word, `color: "#7c3aed"`, `colors: "sunset"` or a list. Any look puts it on a plate. Skins: `neon aurora holo glass crystal clay terminal paper metal`.
- With reduced motion it stands still and fades slowly, so it still reads as working.

## Loaders

A loader is for a whole place that is not ready yet: it has words, time, a way out, and it opens the finished content.

```rust
loader!(label: "Fetching orders")

let busy = state(true);
loader!(open: busy, reveal: "iris", label: "Refreshing", table!(rows))
div![class: "relative", chart(), loader!(overlay, open: busy)]

loader!(delay: 300, slow: 3, timeout: 7, onretry: move || load(), oncancel: move || leave(), label: "Opening your orders")
loader!(card, label: "Setting up your shop", at: 1, steps: [("Create the space", "1 s"), "Copy the products", "Open the doors"])
loader!(payment, vivid, state: paid.get(), done_text: "Paid", failed_text: "The bank said no", onretry: move || pay())
loader!(splash, icon: icons::leaf(), name: "Fernly", ends: 2)
## Skeletons

Put your real page inside, and it becomes its own skeleton. Every line of text turns into a bar exactly as long as the line, every picture and button keeps its size, and nothing moves when the data arrives.

```rust
skeleton!(open: loading, h3![user.name], p![user.bio], btn!("Follow"))
skeleton!(as: stat!("Revenue", "$48,200"))
skeleton!(dashboard)
skeleton!(product, times: 6, cols: 3)
skeleton!(boxed, shape: "avatar+2 btn:end | image/16:9 | line*3 | [badge*3]")
skeleton!(card, failed: error.get(), onretry: move || load())
p!["You have ", skeleton!(inline, width: "3ch"), " new letters."]
```

| For | Settings |
| --- | --- |
| Place | on its own, around your content, `overlay` `fixed` `splash` `route` `top` `foot` `pull` `inline` |
| Veil | `frost` `blur` `dim` `tint` `aurora` `clear` `bones` |
| Scenes | `chat` `map` `file` `image` `code` `payment` `queue` `chart` `travel` `video` `list` `ai` `build`, your own `art:`, or any form of `spinner!` |
| Words | `label:` `text:` `note:` `words:` `tips:` `quote:` `by:` `lang:` |
| How far | `value:` `bar` `bytes:` `total:` `eta:` `steps:` `at:` `log:` `place:` |
| Time | `delay:` and `least:` in milliseconds, `slow:` `timeout:` `ends:` in seconds, `slow_text:` `late_text:` |
| A way out | `onretry:` `retry:` `oncancel:` `retry_text:` `cancel_text:` |
| End | `state:` `done_text:` `failed_text:` `finish` `reveal: "fade"` `"blur"` `"rise"` `"iris"` `"wipe"` `"curtain"` `"slide"`, `focus` |

- The time is kept by CSS, so `delay:`, `slow:`, `timeout:` and `ends:` also work in `loading.rs`, where no code runs.
- Around your content it keeps the height, and the content cannot be pressed or reached with Tab until it is open.
- `offline` tells when the connection is gone.
- `fixed` and `splash` stop the page behind from scrolling and keep Tab out of it, while Cancel and Try again stay in reach. `fixed` needs the CSS property `interactivity` for that (Chrome and Edge from 135); in other browsers Tab still gets behind it. `splash` hides the page behind, so it works in all. Give `focus: "id"` to send the keyboard back when the loader leaves.
- Loaders are not printed, the content behind them is.
| Your content | `open:` (or `ready:`) `as:` (or `like:`) `refresh` `reveal: "clear"` `"blur"` `"wipe"` `"none"` |
| Drawings | `text` `circle` `image` `row` `card` `article` `product` `profile` `stats` `chart` `table` `list` `feed` `chat` `calendar` `kanban` `player` `map` `dashboard` `page` and 50 more, or `kind:` with a name |
| Your own drawing | `shape:` with a bar for a new row, a space for side by side, `[ ]` for a group, `{ }` for a frame, `*3` for times, `/3` for columns, `:40` for a width in percent |
| How many | `lines:` `rows:` `cols:` `times:` `fade` `boxed` `plain` |
| Size | the five sizes, corners, `width:` `height:` `ratio:` `inline` |
| Motion | `shimmer` `sweep` `scan` `pulse` `wave` `breathe` `glow` `type` `draw` `stagger` `none`, `every:` `angle:` `light:` |
| Materials and looks | `aurora` `holo` `metal` `neon` `clay` `crystal` `paper` `terminal` `dots` `hatch` `blueprint`, and every style and color, `color:` `colors:` `blur:` `on:` |
| Time and trouble | `delay:` `min:` `slow:` `slow_text:` `failed:` `failed_text:` `onretry:` `retry_text:` `message:` |
| Readers | `label:` `lang:` `quiet` |
| Classes | `class:` `bone_class:` `line_class:` `media_class:` `round_class:` `frame_class:` `message_class:` `button_class:` |

An element inside your content can ask for another bone with `data-bone: "keep"`, `"skip"`, `"one"`, `"block"`, `"round"`, `"shape"` or `"hide"`. Wrapped content says "Loading" once to a screen reader and cannot be focused until it is ready. A drawing alone is silent, so that twelve cards do not speak twelve times: give one of them a `label:`. A `skeleton!` with `min:` or `onretry:` keeps state, so put it in a component of its own when it sits inside an `if` or a loop.
## Empty states

```rust
empty!("Your cart is empty", text: "Everything you add waits here.", cta: "Start shopping", href: "/shop")
empty!(nomatch, term: find.get(), maybe: ["Mango", "Peach"], onpick: move |name| find.set(name))
empty!("Get your shop ready", steps: ["Add a product", "Set up payments", "Open the doors"], remember: "shop-start")
empty!("Orders did not load", broken, onretry: move || load(), retry_in: 8, auto)
empty!("No boards yet", ghosts: "board", noart, cta: "New board", onaction: move || create())
empty!("No payments yet", colspan: 3)
```

An empty state is a quiet invitation inside a page. Its picture comes from the title: Rust reads `"Your cart is empty"`
while it compiles, picks the cart, and only this drawing is in the program. There are sixty, each in four materials, and
they take the color of your app in light and dark.

Most need nothing that runs. `remember:` `hotkey:` `onstep:` `onsend:` `onretry:` `retry_in:` `auto` `until:` and `copy`
keep state: put an empty state with one of them in a component of its own when you draw it in a loop or an `if`.

| `empty!` | Words and settings |
| :--- | :--- |
| Why | `first` `nomatch` `filtered` `done` `denied` `broken` `offline` `deleted` `archived` `soon` `limit` `connect` `waiting` `setup`, or `kind:` |
| Picture | `art:`, `draw:` (`soft` `duotone` `line` `iso`), `drawing:`, `icon:`, `image:` `alt:`, `media:`, `noart`, `follow` `still` |
| Behind it | `ghosts:` (`list` `table` `cards` `chat` `board` `calendar` `chart` `gallery` `files` `mail`) |
| Words | `eyebrow:` `badge:` `text:` `points:` `tip:` `note:` `footer:` `lang:` (14 languages) |
| Buttons | `cta:` `href:` `onaction:`, `cta2:` `href2:` `onsecond:`, `more:` `link:`, `action:`, `hotkey:` `busy:` |
| Search | `term:` `maybe:` `suggest:` `pick_href:` `onpick:` |
| First steps | `steps:` `step:` `onstep:` `remember:`, `starters:`, `links:`, `logos:`, `people:` |
| Ask | `field:` `field_kind:` `onsend:` `thanks:` `field_to:`, `drop:` `accept:` `onfiles:`, `code:` `prompt:` `copy` |
| Time | `onretry:` `retry_in:` `tries:` `auto`, `until:` `ended:` `onend:`, `used:` `of:` |
| Layouts | `left` `split` `card` `hero` `full` `compact` `banner` `mini` `inline` `colspan:`, and `open:` to glide away |
| Frames and skins | `dashed` `boxed` `dots` `spotlight` `corners`, `neon` `aurora` `clay` `crystal` `holo` `terminal` `paper` `metal`, `tint:`, every look and color |

`sceneitem("Add a product")` makes a step, a card, a link or a line, with `.text()` `.at()` `.href()` `.icon()` `.art()`
`.image()` `.badge()` `.value()` `.done()` `.strong()` `.onpick()`.

## Result pages

```rust
result!(btn!("Go home", primary, href: "/"))
result!(notfound, from: path, pages: [("Pricing", "/pricing"), ("Blog", "/blog")], search: "/search", cta: "Go home")
result!(error, onretry: move || load(), retry_in: 10, request: "req_8Fk2mQ71x", details: report)
result!(paid, amount: "€ 48.20", receipt: [("Order", "#1042"), ("Card", "•••• 4242")], copy, print, confetti)
result!(booked, ticket, title: "Lisbon to Porto", receipt: [("Coach", "4"), ("Seat", "21A")], barcode: "LP-0912-21A")
result!(soon, poster, until: "2026-12-24 18:00")
```

A result is the end of a journey: a status page, a payment, a booking. One word brings the title, the sentence, the color
and the drawing, and every zero in a number is a window with a small world in it. Put one with `full` in `not_found.rs`,
`error.rs`, `global_error.rs`, `unauthorized.rs` and `forbidden.rs`.

`onretry:` `retry_in:` `next:` `until:` `onrate:` `onsend:` `copy` `print` `save:` `share:` `hotkey:` and `auto` keep
state: put a result with one of them in a component of its own when you draw it in a loop or an `if`.

| `result!` | Words and settings |
| :--- | :--- |
| Status pages | `notfound` `error` `forbidden` `badrequest` `unauthorized` `paywall` `method` `timeout` `conflict` `gone` `toolarge` `teapot` `invalid` `toomany` `legal` `notbuilt` `gateway` `busy` `slow`, or `code: 429` |
| Money | `paid` `declined` `pending` `refunded` `subscribed` `cancelled` `trialover` |
| Orders and accounts | `ordered` `booked` `sent` `invited` `welcome` `checkmail` `verified` `expired` `signedout` `newpassword` `unsubscribed` `goodbye` |
| Work | `success` `empty` `uploaded` `partly` `deployed` `exported` `received` `voted` `scored` `levelup` `waitlist` `soon` `region` `oldbrowser` `update` `scheduled` `maintenance` `offline` |
| The number | `code:`, `code_look:` (`window` `solid` `glass` `glitch` `liquid` `neon` `dots` `outline` `cut` `flap`), `push` |
| The sign | `mark:` (`tick` `cross` `alert` `wait`), `confetti` |
| Money and facts | `amount:` `amount_text:`, `receipt:` `receipt_title:`, `barcode:` (Code 39), `aside:` |
| Lost | `from:` `pages:`, `search:`, `links:` |
| What went wrong | `request:`, `details:` `details_title:`, `onretry:` `retry_in:` `tries:` `auto` |
| Going on | `next:` `after:`, `cta:` `href:` `onaction:`, `rate:` `onrate:` |
| Tools | `copy` `print` `save:` `share:`, `snippet:` for a line of code |
| Layouts | `ticket` `receipt` `poster` `mosaic` `inside`, and those of `empty!`; `full` `plain` |
| Also | every other setting of `empty!` |
## Reading progress

```rust
readbar!()
readbar!(of: "story", parts: [("start", "The start", 2), ("winter", "A long winter", 3)], below: "navbar", offset: 56)
readbar!(pill, parts: chapters, violet)
readbar!(spine, sticky, parts: chapters)
readbar!(ring, remember: "my-post")
readbar!(path: "mountain", icon: icons::flag(), emerald)
readbar!(inside, finish, ondone: move || read.set(true))
readbar!(finish, confetti, next: ("The harbour at night", "/harbour"))
```

A plain `readbar!()` is a few lines of CSS with no state. `of:` measures one article by its id: 0 % when its first line
arrives, 100 % when its last line is seen, never the comments or the footer. `parts:` are the headings, as
`(id, name)` or `(id, name, minutes)`. Percent, minutes, chapter and color all come from one number, so they never
disagree, also when a picture loads late or the window changes its size.

What needs Rust (`bind:` `percent:` `onread:` `onpart:` `onend:` `ondone:` `remember:` `keys` `spoken`) has a state: keep it out of
an `if` or a `match`. `inside, bottom` goes after the text of the box.

On a phone a `ring` or `liquid` in a corner steps aside while one reads down and comes back on the way up and at the end;
`stay` keeps it there.

Browsers without scroll timelines but with CSS anchor positioning still get every line and chapter bar at the `top` or
`bottom` of the window, for the page and for `of:`, in CSS alone. There the chapters are as wide as their minutes and none is marked, and
the percent, the minutes, the ring and the other forms need a state: add `everywhere`, or any setting with a state, and the
bar measures the page itself. A box (`inside` `scroller:`) shows its chapters as links only. Browsers with neither show
the chapters as links and no line.

| `readbar!` | Words and settings |
| :--- | :--- |
| Measures | the page, `inside` (the box around it), `of:`, `scroller:`, `across`, `pages`, `value:`, `play:` |
| Forms | a line, `segments` `dots` `ticks` `border` `ring` `liquid` `pill` `map` `spine` `ribbon` `book` `wave` `number`, `path:` with `view:`, `title:` with `text:`, `written:` |
| Place | `top` `bottom` `left` `right` `center` `inline` `attached` `sticky`, `below:` `offset:` `line:` |
| Says | `minutes:` `words:` `speed:`, `percent`, `icon:`, `each` |
| When | `after:` (an id or pixels), `shy` `idle` `leave` `stay` |
| At the end | `finish` `confetti` `next:` |
| Look | any color, `color:` `colors:` `shift`, `glow` `comet` `track` `over`, `height:` `tall:`, `neon` `aurora` `clay` `crystal` `holo` `terminal` `paper` `metal` |
| Words | `lang:` (15 languages), `label:` `parts_text:` `left_text:` `done_text:` `top_text:` `resume_text:` `next_text:` `close_text:` |
| Classes | `bar_class:` `track_class:` `tip_class:` `item_class:` `label_class:` `value_class:` `panel_class:` `next_class:` |

## Modals

```rust
modal!("Invite people", trigger: "Invite", field!("Email"), autofocus, no: "Cancel", yes: "Send invite")
modal!("Remove member?", trigger: btn!("Remove", red, outline), red, icon: icons::trash(), text: "Grace will lose access.", no: "Cancel", yes: "Remove")
modal!("Create a team", trigger: "Start", steps: [modalstep("Name").body(name).ready(named), modalstep("People").body(people)], onconfirm: move || create())
modal!("New note", trigger: "Write", guard: !note.get().is_empty(), textbox!("Note", bind: note), yes: "Save")
modal!("Rename", trigger: "Rename", busy: busy.get(), done: saved.get(), error: failed.get(), field!("Name"), yes: "Rename", onconfirm: move || rename())
modal!("Settings", open: shown, yes: "Save", onclose: move |why| log(why))
```

A plain modal is the browser's own popover: it opens, closes, takes the cursor and gives it back without any state, so it
can sit in a loop or an `if`. On a phone it is a sheet at the bottom. `open:` `at:` `steps:` `guard:` `busy:` `done:`
`expires:` `remember:` `yes_keys:` `hotkey:` `onopen:` `onclose:` `onconfirm:` `onexpire:` `onstep:` `swipe` `drag` and `read` keep
state: put such a modal in a component of its own when you draw it in a loop or an `if`.

`open: state` draws the modal in place. A parent with a CSS `transform` or `filter` can cut it, so write it near the end of the
page. Without a `trigger:` give `back_to: "id"`, the id of the button that gets the cursor back.

A modal is not a permission. Everything here runs in the visitor's browser, also `read`, `expires:` and `persistent`: check
again on your server.

| `modal!` | Words and settings |
| :--- | :--- |
| Head | title, `text:` `eyebrow:` `badge:` `icon:` `back` with `onback:`, `actions:`, `no_close` |
| Across the top or beside | `image:` with `alt:`, `video:` with `poster:`, `art:`, `media:`, `aside:` |
| Body | children, `tabs:`, `steps:` with `at:` `progress:` `onstep:`, `loading` |
| Foot | `no:` `yes:` `other:` `note:` `hints:` `footer:`, `yes_href:` `yes_icon:` `yes_keys:` |
| Opens | `trigger:`, `open:`, `hotkey:`, `id:` with `"popovertarget"` |
| Closes | outside click, Escape, `close!(…)`, `persistent`, `guard:`, `expires:`, `swipe`, `stay`; `onclose:` hears why (`ModalEnd`) |
| Works | `busy:` `error:` `done:` `done_text:`, `read`, `remember:` |
| Place | `center` `top` `bottom` `side` `corner` |
| Size | `xs` to `xl`, `wide` `full` `fit` `tall`, `width:`, `drag` `resize` `expand` |
| Look | any color, any corner, `blur` `centered` `stacked` `plain` `framed`, `frost` `aurora` `neon` `crystal` `clay` `paper` `terminal` |
| Words | `lang:` (15 languages), `label:` `guard_title:` `guard_text:` `guard_stay:` `guard_leave:` `remember_text:` `read_text:` `done_text:` |
| Classes | `class:` `trigger_class:` `panel_class:` `header_class:` `title_class:` `text_class:` `body_class:` `footer_class:` `media_class:` `aside_class:` |

`modalstep("Name")` takes `.text` `.body` `.ready(bool)` `.why` `.yes` `.focus(id)`. `close!("Done")` closes the modal around it,
`close!(x)` draws only the ×, `close!("Close", of: "id")` closes another one.
## Drawers

```rust
drawer!("Filters", trigger: "Filters", left, sheet, yes: "Show results", filters)
drawer!("Nearby", trigger: "Nearby", bottom, snaps: [30, 60, 95], at: height, places)
drawer!("Edit profile", trigger: "Edit", guard: changed, yes: "Save", yes_keys: "Mod+Enter", profile_form())
drawer!("Notes", trigger: "Notes", resize, push, min: 300, max: 760, remember: "notes", notes)
drawer!("Northwind", rail, left, levels: [drawerlink("Inbox").icon(icons::inbox()).now(true)])
drawer!("After Rain", inside, bottom, open: up, peek: 72, mini: strip, controls)
```

A plain `drawer!` is the browser's own popover: it opens, closes and gives Escape with no WebAssembly. These settings
follow the finger or keep something, so they need Rust in the browser: `open:` `at:` `snaps:` `peek:` `swipe` `edge` `resize` `remember:` `guard:`
`levels:` `reset:` `yes_keys:` and every `on…:`. Keep a drawer out of an `if` or a `match`, or give it a component of its own.

A sheet follows the finger from its grip and head, and from its body once the body is scrolled to its top. A flick goes to
the next height, a slow pull to the nearest, and below the lowest one it closes. The grip is a button: press it, or use
the arrow keys, Home and End.

While `guard:` is true, every way of closing but `yes:` asks first. Inside another popover that Escape closes, Escape
closes that one too: open a guarded drawer from the page itself. A drawer is not a permission: check on the server again
what it sends. `remember:` keeps numbers only, never what is inside.

With `open:` your page decides, and your `onclick:` replaces the closing click of `yes:`. `onclose:` hears why: `escape`
`outside` `close` `no` `yes` `swipe` `pick` `discard` or `code`.

| `drawer!` | Words and settings |
| :--- | :--- |
| Place | `right` `left` `top` `bottom`, `sheet` (a bottom sheet on a phone), `floating` `center` `inside` `inline` `rail` `folded` |
| Size | `xs` to `xl`, `width:` `height:` `full` `expand`, `resize` with `min:` `max:`, `remember:` |
| Heights | `snaps:` `snap:` `at:` `peek:` `mini:` |
| Hands | `swipe` `no_swipe` `edge` |
| The page | `modeless` `push` `blur` `persistent` `no_close` `back_to:` |
| Head | `title:` `text:` `icon:` `eyebrow:` `badge:` `count:` `actions:` `bar:` `cover:`, `onback:` `onprev:` `onnext:` `prev_off:` `next_off:` |
| Body | `levels:` with `drawerlink("…")` and `.text .icon .badge .group .href .now .danger .off .stay .run .inside`, `newest` `loading:` |
| Foot | `no:` `yes:` `yes_busy:` `yes_off:` `yes_keys:` `note:` `error:` `reset:` `footer:` |
| Look | any color for `yes:`, `skin: "glass"` `"paper"` `"aurora"`, corner words |
| Says | `lang:` (15 languages), `words: [("close", "Shut")]` |
| Tells | `onopen:` `onclose:` `onsnap:` `onreset:` |
| Classes | `class:` `trigger_class:` `panel_class:` `header_class:` `title_class:` `body_class:` `footer_class:` |
## Confirm dialogs

```rust
confirm!("Delete file?", text: "It will be gone for good.", trigger: "Delete", yes: "Delete", onclick: move || remove())
confirm!(kind: "delete", name: "invoice-march.pdf", trigger: "Delete", onyes: move || remove())
confirm!("Delete the workspace?", critical, trigger: "Delete", lost: ["1,284 orders"], type: "northwind", hold, onyes: move || remove())
confirm!("Message archived", undo: 6, trigger: btn!("Archive"), onyes: move || archive(), onundo: move || {})
```

Nobody answers it by accident. Cancel has the focus. For a third of a second after it opens nothing in it can be pressed,
so a double click only opens it, and the second click of a double click on the confirm button reaches nothing. One opening
gives one answer. A key that is held down never confirms, and on `critical` Enter does not either.

A question with a `trigger:` opens and closes without WebAssembly. What counts, checks or remembers keeps state: `open:`
`onyes:` `onno:` `onclose:` `type:` `hold` `slide` `ticks:` `wait:` `password:` `code:` `approver:` `save:` `undo`
`remember:` `busy:` `done:` `expires:` `inline` `enter` `focus_next:` `level:` and `critical`. Keep those out of an `if` or a loop. For a long
list use one dialog with `open:` for all rows.

`open:` draws the dialog where it stands in the page: a parent with a transform, a filter or `contain` can cut it off, and
inside another open dialog Escape closes both. `focus_back:` names the button that gets the focus back.

A dialog is not a permission. The server must check the password, the code and the right to do this again. What is typed
goes to `onsecret:` once, is then forgotten, and is never in the HTML, an address or storage.

| `confirm!` | Words and settings |
| :--- | :--- |
| Ready questions | `kind:` with `delete` `delete many` `leave` `sign out` `sign out everywhere` `remove member` `transfer` `revoke` `reset` `publish` `send` `pay` `cancel plan` `overwrite` `discard` `restart` `permission`; `name:` `count:` |
| How careful | `ask` `warn` `critical`, or `level:` with `info` `ask` `warn` `danger` `critical` |
| Says what happens | `effects:` `lost:` `kept:` `files:` `people:` `more:` `changes:` `cost:` `cost_text:` `risk:` |
| Costs an effort | `type:` (or `phrase:`) with `loose` `paste`, `hold` `hold: 1.5`, `slide`, `ticks:`, `wait: 5` with `eager` |
| Proof | `password:` `code: 6` `onsecret:`, `approver:` `approved:` `onrequest:` |
| Buttons | `yes:` `no:` `save:` `footer:` |
| Work | `busy:` `failed:` `done:` |
| Time | `expires: 20`, `undo: 6` with `onundo:`, `remember: "name"` (not for `danger` and `critical`) |
| Tells you | `onclick:` `onyes:` `onno:` `onsave:` `onopen:` `onclose: \|why: String\| …` |
| Forms | a dialog (a sheet on phones), `near` `inline` `card`, `system`, `open:` |
| Place | `center` `top` `end` `blur`, `persistent` `no_close` |
| Focus | `enter` `focus_next:` `focus_back:` |
| Look | any color, size and corner, `aurora` `neon` `clay` `crystal` `paper` `terminal` `metal`, `still`, `haptic` `sound` |
| Words | `lang:` (15 languages), `words: [("again", "Skip this")]` |
| Classes | `trigger_class:` `panel_class:` `header_class:` `title_class:` `text_class:` `icon_class:` `body_class:` `footer_class:` `yes_class:` `no_class:` |
## Command palettes

```rust
command!(items: ["New file", "Open…", "Settings"], keys: "mod+k")
command!("Search docs…", items: ["Install", "Pages"], hrefs: ["/docs/install", "/docs/pages"])
command!("Work…", keys: "mod+k", remember: "commands", calc, onrun: move |run| act(run.id), items: [
    cmdrow("New issue").icon(icons::plus()).keys("mod+shift+i").also("bug ticket"),
    cmdrow("Assign to…").choose("Person", ["Mira", "Jonas"]).field("Note"),
    cmdrow("Change theme").rows(["Light", "Dark"]),
    cmdrow("Issue 128").acts([cmdrow("Copy link").stay(), cmdrow("Delete").confirm("Delete it?")]),
    cmdrow("Transfer").off("Only owners can do this"),
])
command!("Customers…", results: found.get(), results_for: text.get(), onsearch: move |typed| ask_server(typed))
command!("Search this site", bar, items: pages)
```

The search forgives small mistakes, accents and the wrong keyboard layout, knows first letters (`gc` finds "Git commit")
and several words in any order, and puts the best match first. It opens in the top layer, so no box can cut it off.
Backspace in the empty field goes one page back, ⌘K or → opens the actions of a row. Greying a row out or asking twice is
help, not protection: the server must check again. It keeps state, so inside an `if` or a loop give it a component of its own.

| `command!` | Words and settings |
| :--- | :--- |
| One row | `cmdrow("…")` with `.id()` `.icon()` `.text()` `.group()` `.keys()` `.badge()` `.value()` `.avatar()` `.photo()` `.picture()` `.sign()` `.color()` `.also()` `.to()` `.run()` |
| What it does | `.rows([..])` a page, `.choose("…", [..])` and `.field("…")` ask, `.acts([..])` actions, `.on(true)` a switch, `.off("why")` `.danger()` `.confirm("…")` `.stay()` `.pin()` `.global()` `.mode("@")` |
| Beside the list | `preview` shows `.about()` `.cover()` `.fact("Team", "Web")` |
| Rows | `items:` `hrefs:` `suggest:` `recent: 5` `remember: "name"`, and your own `item!` as children |
| From a server | `onsearch:` `wait:` `results:` `results_for:` `loading:`, `create:` `oncreate:`, `ask:` `onask:` |
| Search | `modes: [("@", "People")]` `calc` `grouped` `history` `voice` `keep` `bind:` |
| Keys | `keys: "mod+k"` opens it, `global` lets the shortcuts of the rows work on the page, `vim` |
| Forms | `inline` `bar` `spotlight` `grid` `columns:` `multiple` `dense` `no_foot` `no_close` `persistent` |
| Tells you | `onrun: \|run\| …` (`id name page values action text`), `onpick:` `onmove:` `onopen:` `onclose:`, `open:` |
| Look | any color, `glass` `aurora` `neon` `terminal` `blur`, sizes and corners |
| Words | `lang:` (15 languages), `words:` `label:` `title:` `placeholder:` `empty:` `trigger:` `footer:` |
| Classes | `trigger_class:` `panel_class:` `input_class:` `list_class:` `item_class:` |
## Keyboard shortcuts

```rust
kbdhelp!(keys: [["⌘+K", "Search", "General"], ["G H", "Go home", "Go"]])
kbdhelp!(live, search, onrun: move |id| run(id), rows: [
    kbdrow("mod+k", "Search").id("search").group("General").icon(icons::search()),
    kbdrow("g then i", "Inbox").group("Go").run(move || open_inbox()),
    kbdrow("e", "Archive").scope("mail-list"),
])
kbdhelp!(inline, edit, share, remember: "keys", maps: [kbdmap("Letters", [("search", "s")])], rows: rows)
kbdhelp!(inline, practice, board: "mac", rows: rows)
kbdhelp!(bar, guide, onrun: go, rows: rows)
kbdhelp!(hold, hints, rows: [kbdrow("mod+e", "Export").at("export-button")])
kbdhelp!(drawer, tabs, rows: kbdset("vscode"))
```

One list runs the shortcuts and shows them, so the help can never be wrong. A plain list is a native popover and needs no WebAssembly. `live` `search` `edit` `practice` `hold` `hints` `guide` `counts` `print` `hotkey:` `remember:` `open:` and the callbacks keep state, so inside an `if` or a loop give it a component of its own.

A shortcut never runs while someone types in a field, an editor or a list box, nor under an open dialog or menu. It is checked twice: when the key goes down, and again on the next frame, just before it runs. `.always()` lifts this for one row, but not in password, code and card fields. The check needs the component to be part of the shown page: inside something with `display: none` its shortcuts stay off.

| For | Settings |
| --- | --- |
| Rows | `keys: [[keys, text, group]]`, `rows:` with `kbdrow(keys, text)` and `.id` `.group` `.scope` `.at` `.hint` `.also` `.icon` `.badge` `.run` `.disabled` `.fixed` `.always`; `kbdset(name)`: `text` `browser` `vim` `vscode` `reader` |
| Keys | `mod+k`, `g then i` or `G I`, `j / down` for two ways; `system:` fixes Mac or Windows, `systems` shows a switch |
| Form | a dialog, or `drawer` `left` `popover` `inline` `bar` `float`; `tabs` `columns:` `dense` `divided` `bare` `center` `top` `blur` |
| Finding | `search`, also by pressing the keys; `live` lights the row; `board:` `layout:` draw the keyboard |
| Changing | `edit` `share` `maps:` `remember:` `onchange:`; clashes ask first, keys of the browser are marked |
| Learning | `practice` `counts` `guide` `timeout:` `hold` `hold:` `hints` |
| Running | `onrun:` `hotkey:` `scope:` `open:` `back:` `onopen:` `onclose:` (`button` `key` `escape` `outside` `run` `app`) |
| Look and words | any color, `glass` `terminal` `neon` `paper` `mech` `clay`, `title:` `text:` `empty:` `level:` `lang:` (14 languages) `words:` `trigger:` `trigger_class:` `panel_class:` `key_class:` |
## Notification centers

```rust
inbox!(count: 2, onclick: move || mark_all(),
    notif!("Ada commented", text: "Looks great!", time: "2m ago", unread),
    notif!("Deploy finished", time: "1h ago", icon: icons::circle_check(), href: "/deploys"),
)

inbox!(bind: notices, tabs, search, settings, many, remember: "inbox", onact: move |id, name| answer(id, name))
inbox!(drawer, tabs, items: [
    inboxrow("mentioned you in **Launch plan**").from("Mira Holt").kind("mention").quote("Last page?").ago(4).unread().reply(),
    inboxrow("invited you to **Northwind**").from("Jonas Weber").kind("invite").ago(22).unread()
        .acts([inboxact("Accept").done("Accepted"), inboxact("Decline").danger().done("Declined")]),
    inboxrow("liked your drawing").kind("like").ago(55).inside([
        inboxrow("liked your drawing").from("Lea Brandt"), inboxrow("liked your drawing").from("Yuki Mori"),
    ]),
])
```

With `notif!` inside it is HTML and CSS: no state, no WebAssembly. With `items:` or `bind:` it is a whole inbox and keeps
state, so keep it out of an `if` or a loop, or give it a component of its own. `items:` from your app are joined by `.id` with
what the visitor did: a notice you did not change stays read, snoozed or archived.

Reading a notice never moves it. Everything can be undone for 8 seconds, longer while the pointer rests on the undo bar;
`ondelete:` is told only after that. Archive and snooze are told at once, and `onundo:` when they are taken back. A `.danger()`
button asks once more, and a double click is never two answers. The server must still check who may do what.

New notices swing the bell, roll the count and slide in; while the list is scrolled they wait behind a "3 new" pill.
`remember:` keeps ids and marks in this browser, never the text of a notice, and other open tabs follow. Browser notices are
asked for only by a click on their switch and shown only while the tab is hidden.

`.ago(minutes)` and `.at(milliseconds)` grow older by themselves. The server does not know the visitor's clock, so
`.at(…)` gets its day heading in the browser; `.ago(…)` has it at once.

| `inbox!` | Words and settings |
| :--- | :--- |
| Notices | children, `items:`, `bind:`, `count:`, `more:` with `endless` |
| Where | the bell opens a panel (`start` `center` `end` `top` `bottom`), `drawer`, `corner`, `inline`; a sheet on phones; `open:` |
| Bell | `icon:` `trigger:` `dot` `pill`, any look, size and color |
| Parts | `tabs` or `tabs: ["All", "Unread", "Mentions", "Priority", "Snoozed", "Archived"]`, `search` `filter` `many` `priority` `summary` `settings` `hints` `flat`, `footer:` |
| Settings page | `kinds:` and `channels:` as `(id, name)`, `quiet: "22:00-07:00"`, `sound` `haptic` `desktop` `tab_badge` |
| States | `loading` `error:` `offline` `empty:` |
| Tells | `onopen onread onact onreply onarchive ondelete onsnooze onundo onclear onmore onretry onsettings onchange` |
| Words | `title:` `label:` `read:`, `lang:` (15 languages), `words:` |
| Look | `height:` `dense` `glass` `neon` `aurora` `terminal` `paper` `clay` `crystal` `holo`, `trigger_class:` `panel_class:` `list_class:` `row_class:` |

| `inboxrow(…)` | |
| :--- | :--- |
| What | `.from` `.text` `.quote` `.code` `.image` `.file` `.progress` `.href`, `**bold**` in the title |
| Kind | `.kind("mention")` and 23 more bring icon, color and name; `.icon` `.color` `.avatar` |
| State | `.unread` `.pinned` `.urgent` `.mention` `.archived` |
| Answers | `.acts([inboxact(…).done(…)])` with `.quiet` `.danger` `.asks` `.href`, `.reply()`, `.answer(…)` |
| Many | `.inside([…])` unfolds, `.people([…])` names |

`notif!` takes the same parts as settings: `from:` `kind:` `quote:` `code:` `image:` `ago:` `progress:` `people:` `answer:` `actions:`
`urgent` `pinned`. Keys on a row: J K or the arrows, U read, E archive, S snooze, P pin, X pick, R reply, # delete, Z undo.
## Popovers

```rust
pop!("Share", title: "Share it", "Anyone with the link can read this.")
pop!("Account", end, matched, rows: [poprow("Settings").icon(icons::settings()).keys("⌘,"), poprow("Sign out").danger()])
pop!("Delete", rose, sm, title: "Delete it?", yes: "Delete", no: "Keep", onyes: move || remove())
pop!("Quick settings", rows: [poprow("Wi-Fi").page("wifi")], pages: [poppage("wifi", "Wi-Fi").rows([poprow("Home")])])
pop!("Invite", modal, sheet, spotlight, title: "Invite", div![field!("Email"), close!("Send", primary)])
pop!("Ada", hover, wait: 200, emblem: avatar!("Ada Lovelace"), title: "Ada Lovelace", text: "Wrote the first program")
pop!("Edit link", link: "https://otttter.com", onsave: move |link| save(link))
pop!("Show me around", steps: [popstep("new", "Start here"), popstep("search", "Find anything")], remember: "welcome")
```

A plain `pop!` is the browser's own popover: it opens in a layout, inside an `if` and before the page is awake, over
everything and never cut off. It turns to the other side when there is no room, slides along the window's edge, and its
arrow keeps pointing at the trigger. Escape and a click outside close it, and the focus goes back to the trigger.

`calc` `columns` `emojis` `feedback` `filter` `link` `pages` `remember` `rename` `share` `slots` `steps` `hover` `at:` and the
callbacks `onclose` `onrow` `onsave` `onsend` `onfilter` `onstep` keep a memory of their own: give such a popover a
component of its own when it stands in an `if`, a loop or a closure.

With `open:` your page shows and hides it. The panel is then laid over the page, so a parent with a transform or a filter
can cut it off. A browser without CSS anchor positioning shows the panel in the middle of the window, without an arrow.

A popover is not a permission: a `yes:` in the browser asks a person, and your server has to ask who the person is.
Addresses that start with `javascript:`, `data:` or `vbscript:` are refused everywhere, and words are always written as words.

| `pop!` | Words and settings |
| :--- | :--- |
| Place | `bottom` `top` `left` `right` `auto`, `start` `end` `center`, `offset:` `no_arrow` `inline` |
| Size | `xs` `sm` `md` `lg` `xl`, `width:` `height:` `matched` `fit` `flush` |
| Head and foot | `title:` `text:` `emblem:` `badge:` `close`, `yes:` `no:` `onyes:` `onno:` `note:` `footer:` `stay` `busy` |
| Opens | `hover` `wait:`, `open:` with a `State<bool>`, `outside`, `onopen:`, `onclose:` with the reason |
| As a dialog | `modal` `sheet` `spotlight` `persistent` |
| Lines | `rows:` with `poprow`, `pages:` with `poppage`, `onrow:` |
| Ready made | `share:` `targets:`, `feedback` `onsend:`, `rename:` `link:` `onsave:`, `calc`, `emojis` `reactions:` `colors:` `slots:` `onpick:`, `filter:` `columns:` `value:` `onfilter:` |
| Tour | `steps:` with `popstep`, `at:` `onstep:` `remember:` |
| While it waits | `loading` `done:` `failed:` `onretry:` |
| Look | any color, `plain`, `frost` `night` `neon` `aurora` `paper` `terminal` `crystal` |
| Words | `lang:` (15 languages), `words:` |
| Classes | `class:` `trigger_class:` `panel_class:` |
## Dropdown menus

```rust
dropdown!("Options", item!("Edit", icon: icons::pencil(), keys: "⌘E", onclick: move || edit()), sep!(), item!("Delete", red, ask: "Press again to delete", onclick: move || remove()))
dropdown!("File", submenu!("Share", item!("Copy link"), submenu!("Publish to", item!("Blog"), item!("Newsletter"))), item!("Save", keys: "mod+s", live, onclick: move || save()))
dropdown!("Assign", search, show, sheet, bind: team, items: people.iter().map(|one| menurow(&one.name).id(&one.id).avatar(&one.name)).collect::<Vec<_>>())
dropdown!(main: btn!("Merge", primary), primary, solid, item!("Squash and merge", hint: "One tidy commit"))
dropdown!("Products", cols: 2, menugroup!("Build", item!("Editor", hint: "Write together", icon: icons::pencil(), tile: "blue")), menugroup!("Watch", item!("Logs")))
```

One highlight follows the mouse and the keyboard. Menus inside menus open on hover, ArrowRight or a tap, stay open while the
pointer travels to them, and slide in as pages on a phone. Arrows, Home, End, letters, Enter and Escape work, and a pick closes
everything. The menu is the browser's own popover, so it opens before the page is live and is never cut off. With `open:` your
page opens it; it is then drawn in place, and a parent with a `transform` or a `filter` can cut it.

A menu, a `submenu!` and an item with `ask:` or `live` keep a name or a state: in a loop or an `if`, put them in a component of
their own. A menu is not a permission: the server must check again.

| | Words and settings |
| :--- | :--- |
| `dropdown!` | `label:` `icon:` `trigger:` `main:` (split button), `header:` `footer:` `user:` `user_text:` `user_photo:`, `open:` `id:` `lang:` |
| Rows from data | `items:` with `menurow` `menuline` `menutitle` `menuset` `menustrip`, `bind:` (`String`, `Option<String>`, `Vec<String>`), `onpick:`, `show`, `search` `placeholder:` `empty:` |
| Size and place | `top` `bottom` `left` `right` `start` `end` `center`, `wide` `fit` `dense` `cols:` `sheet` `inline`, `trigger_class:` `panel_class:` |
| How it opens and stays | `by: "hold"`, `by: "right"`, `stay` |
| Material | `glass` `aurora` `neon` `terminal` `paper` `clay` |
| `item!` | `icon:` `hint:` `keys:` `text:` `badge:` `end:`, `tile:` `dot:` `avatar:` `photo:` `picture:`, `href:` `external`, `new` `loading` `disabled` `why:` |
| Choices | `checked:` `radio:` `switch:`, or `bind:` with `value:` (a `bool` flips, a `String` is replaced, a `Vec` gains or loses it) |
| Safe and fast | `ask:` waits for a second press, `live` makes the shortcut in `keys:` work on the page |
| `submenu!` | a row like `item!` with rows inside; `wide` `back:` `panel_class:`; also inside `ctxmenu!` and `barmenu!` |
| `menugroup!` | a heading and its rows, a column under `cols:`, `quick` for a row of icons |
## Context menus

```rust
ctxmenu!(
    head,
    area: div![
        div![data-ctx: "file", data-ctx-id: "plan", data-ctx-label: "Autumn plan.pdf", "Autumn plan.pdf"],
        div![data-ctx: "folder", data-ctx-id: "photos", data-ctx-label: "Photos", "Photos"],
    ],
    items: [
        ctxitem("Open").icon(icons::folder_open()).keys("mod+o"),
        ctxitem("Share").only("file").under(["Copy link", "Email"]),
        "-",
        ctxitem("Delete").danger().sure("Delete {name}?"),
    ],
    onpick: move |pick: CtxPick| run(pick.id, pick.hit.id),
)
ctxmenu!(item!("Copy", icon: icons::copy()), sep!(), item!("Delete", red))
ctxmenu!(radial, hint: "Right-click the canvas", items: ["Draw", "Shape", "Text", "Undo"])
```

It opens exactly at the pointer, in the top layer, so no box around it cuts it off, and it never leaves the screen. One
menu serves a whole list: `data-ctx` names the kind of a row, `.only("file")` shows a line for that kind, and
`onpick:` is told what was hit. A right-click elsewhere moves the menu. Text fields inside the area keep the browser's own menu, and so
does everything under `data-native`.

On touch, press and hold: the thing sinks, rises over a blurred page and the menu stands beside it. If a parent of the
area has its own `z-index`, `transform` or `filter`, the thing rises only within that parent: use `still` there.

The menu needs WebAssembly and keeps a state: one inside an `if` or a loop belongs in a component of its own. `inline`
draws it open in the page. In browsers without CSS anchor positioning the menu moves inward at an edge instead of
flipping, and a submenu starts at the top of its menu.

A hidden or greyed row is not a permission: the server must check again.

| `ctxmenu!` | Words and settings |
| :--- | :--- |
| Rows | `items:` with `ctxitem(…)` `ctxsep()` `ctxtitle(…)`, `quick:` (icons on top), `reactions:`, or `item!` `sep!` `menulabel!` as children |
| A row | `.icon` `.hint` `.keys` `.badge` `.image` `.color` `.href` `.id` `.value` `.run` `.danger` `.sure` `.off` `.off_if` `.loading` `.on` `.radio` `.stay` `.under` |
| When | `.only("kind")` `.one()` `.many()`, `picked:` (the selected ids), `{name}` and `{n}` in a label |
| Area | `area:` `hint:` `page`, `data-ctx` `data-ctx-id` `data-ctx-label` `data-ctx-text` `data-ctx-image`, `data-native`, `native_twice`, `disabled` |
| Forms | `search`, `radial`, `inline`, `recent` with `remember:` |
| Head and foot | `head`, `title:` `text:` `image:`, `header:` `foot:` |
| Touch | `lift` `still`, `delay:` |
| Tells | `onopen:` (`CtxHit`), `onpick:` (`CtxPick`), `onclose:` (`pick` `away` `escape` `tab` `scroll` `again` `app`), `open:` |
| Look | any color with `solid`, `glass` `aurora` `neon` `clay` `crystal` `terminal` `sketch` `paper`, `width:`, `noring`, `haptic` `sound` |
| Words | `lang:` (15 languages), `words:`, `label:` |
| Classes | `area_class:` `panel_class:` `row_class:` |
## Tooltips

```rust
tip!("Copy", iconbtn!(icons::copy(), label: "Copy"))
tip!("New window", btn!("New"), bottom, keys: "mod+shift+N")
tip!("Only an owner can delete this", kind: "warning", btn!("Delete", red, disabled))
tip!("Copy the link", copy: "https://nimbus.example/7Q2K", iconbtn!(icons::link(), label: "Copy the link"))
tip!(title: "June", value: "$48,200", trend: 12.4, chart: [21, 24, 30, 48], btn!("Revenue"))
p!["Pages are ", tip!("Drawn before any code runs.", on: "rendered on the server"), "."]
tipgroup!(glide, tip!("Bold", iconbtn!(…)), tip!("Italic", iconbtn!(…)))
```

| For | Settings |
| --- | --- |
| Place | `top` `bottom` `left` `right` with `start` `end`, `auto`, `no_arrow` |
| Time | `wait: 300` `delay` before it shows, `linger: 500` after the pointer has left, `more:` a second part that opens when you stay |
| Words and signs | the hint, `title:` `icon:` `keys:` (or `kbd:`), `kind:` `"info"` `"success"` `"warning"` `"danger"` `"tip"` |
| Inside | `image:` `video:` `alt:` `avatar:` `status:` `value:` `trend:` `chart:` `rows:` `rating:` `progress:` `colors:` `steps:` `code:` `link: ("Read more", "/docs")` `foot:` `timer:` `typed` |
| What it explains | anything you put in, or `on: "a word"`, `help` (a question mark), `cut` (only when the text does not fit) |
| Does | `copy:` and says “Copied”, `done:` with `said:` for your own actions, `follow` `follow_x` `follow_y` the pointer, `open:` from code, `shown` always |
| Touch | press and hold, or `tap`; `through` lets the pointer pass |
| Looks | any color, `light` `invert` `soft` `glass` `gradient` `glow`, `neon` `aurora` `clay` `crystal` `terminal` `paper`, sizes and corners, `wrap`, `tip_class:` |
| Several | `tipgroup!(…)`: the first waits, the rest come at once; `glide` slides one bubble from thing to thing |

A tooltip is plain HTML and CSS: no hook, no handler, so it may stand in a loop or an `if`. Only `copy:` and `follow` keep state and need a component of their own there. On a button or a link it opens in the browser's top layer where the browser knows `interestfor` (Chrome and Edge): nothing cuts it off and Escape closes it. Elsewhere, and around plain words, it is placed by CSS next to its thing: a parent that both hides its overflow and has a `transform` can still cut it, and Escape does not close it. A disabled button gets a stop for the Tab key, so its reason can be read. Never put something in a tooltip that people must see.
## Hover cards

```rust
hovercard!(trigger: a![href: "/ada", "@ada"], title: "Ada Lovelace", p!["First programmer."])
hovercard!(trigger: avatar!("Mira Solberg"), card: Peek::person("Mira Solberg").role("Design lead").status("online").follow(false),
    onact: move |on| follow(on))
hovercard!(trigger: "ebb", card: Peek::term("ebb").speech("noun").text("The movement of the tide out to sea."))
hovercard!(trigger: a![href: "/pull/482", "#482"], mark, card: Peek::issue("Cards jump").number("482").state("merged").added(120).removed(14))
hovercard!(trigger: "Filip", loading: !loaded.get(), onopen: move || load(), card: Peek::person("Filip Rask"))
hovercard!(trigger: "Gro", failed: problem.get(), onretry: move || load(), card: Peek::person("Gro Vik"))
hovercard!(inline, card: Peek::place("Kaffe Havn").rating(4.8).hours("Open until 18:00"))
```

A card opens after 300 ms, or when the Tab key reaches its trigger, and stays 150 ms so that the pointer can travel into it.
Cards side by side in one parent follow each other at once and glide from one to the next. All of this is CSS: it works
before WebAssembly has started. On a phone a tap on a text or a picture opens the card as a sheet; a link stays a link there, and `tap`
puts a small button beside it.

`Peek` has twenty kinds. Each draws only what you give it: `person` `firm` `repository` `issue` `page` `product` `place` `event`
`file` `term` `convert` `stock_price` `weather` `metric` `commit` `song` `day` `swatch` `code` `note`. Texts are always texts, and
an address such as `javascript:` is refused. A button in a card is not a permission: the server must check again.

Browsers with `interestfor` and anchor positioning keep the card above everything and never cut it off. Others open it with `:hover`,
in the page: there a parent with `overflow: hidden` can cut it when anchor positioning is missing, and Escape does not close it.
`open:` always draws in the page. Escape closes a card together with what it stands in: the outer card, or an open dialog.

| `hovercard!` | Words and settings |
| :--- | :--- |
| Opens on | `trigger:`, `open:`, `tap`, `mark`, `inline` (always there) |
| Time | `delay` `instant`, `delay:` `close:` in milliseconds |
| Place | `top` `bottom` `left` `right`, `start` `center` `end`, `gap:`, `no_arrow` |
| Content | `card:`, or your own with `title:` `text:` `icon:` `footer:` |
| States | `loading` `failed` `missing` `private`, `loading:` `failed:`, `pin` |
| Tells you | `onopen:` (once) `onact:` `onretry:` |
| Look | `xs` to `xl`, `width:`, `scroll`, `square` `rounded` `pill`, `glass` `night` `aurora` `paper` `terminal`, `skin:` |
| Words | `label:`, `lang:` (15 languages) |
| Classes | `class:` `card_class:` |

## Navbars

```rust
navbar!(brand: "Acme", sticky, glass, navlink!("Docs", "/docs"), navlink!("Blog", "/blog"), end: btn!("Sign in", sm))
navbar!(brand: "Acme", floating, hover, items: [
    navlist("Products", [navset("Build", [navitem("Editor", "/editor").text("Write together")]), navset("Run", [("Hosting", "/hosting")])])
        .promo(navpromo("Version 3", "Twice as fast.", "/v3")).foot("All products", "/products"),
    navitem("Pricing", "/pricing").badge("New"),
])
navbar!(brand: "Fjord", over, on_dark, shrink, center, items: [("Cabins", "/cabins"), ("Boats", "/boats")])
navbar!(brand: "Maple", drawer, navmenu!("Learn", cols: 2, navlink!("Guides", "/guides", text: "Step by step"), foot: a![href: "/learn", "All"]))
```

The links are drawn once: a row on wide screens, a panel, a drawer or a full page menu on phones. Menus are `details` elements, so
they open, close and unfold without WebAssembly, and close when the visitor moves to another page. `bind:` `onpick:` `hide` `keys`
`closable` and `remember:` need WebAssembly; Escape closes a menu only with `keys`. An address such as `javascript:` is refused.

The gliding mark needs anchor positioning and `over`, `island`, `shrink` and `progress` need scroll animations. Without them the current
link keeps its own background, and an `over` bar is painted from the start.

| `navbar!` | Words and settings |
| :--- | :--- |
| Content | `brand:` `home:` `items:` `end:` `tools:` `search:` `notice:` `notice_href:` `skip:` |
| Items | `navitem` `navlist` `navset` `navpromo`, `.icon` `.text` `.badge` `.id` `.current` `.disabled` `.external` `.cols` `.promo` `.foot` |
| Scrolling | `sticky` `hide` `over` `on_dark` `island` `shrink` `progress`, `page:` and `height:` for an area of its own |
| Place | `center` `split` `right` `tiers`, `floating` `wide` |
| Current link | from the address, `current:` `bind:` `spy`, `mark:` with `pill` `box` `line` `top` `glow` `dot` `none` |
| Phones | `collapse:` with `sm` `md` `lg` `xl` `always` `never`, `drawer` `full` |
| Menus | `hover`, `keys` |
| Tells you | `onpick:` `onclose:` |
| Strip | `closable` `remember:` |
| Look | `solid` `soft` `outline` `ghost` `gradient` `glass` `dashed` `shadow`, `glow` `neon` `aurora` `holo` `clay` `raised` `cyber` `crystal` `terminal` `sketch`, `beam`, `xs` to `xl` |
| Words | `label:`, `lang:` (15 languages) |
| Classes | `class:` `links_class:` `menu_class:` `notice_class:` |
## Sidebars

```rust
sidebar!(title: "Docs", navgroup!("Start", navlink!("Install", "/docs/install")), navlink!("Pages", "/docs/pages"))
sidebar!(brand: "Acme", collapse, shadow, user: "Ada Lovelace", items: [
    sideitem("Home").href("/").icon(icons::layout_dashboard()),
    sideitem("Projects").icon(icons::folder()).rows([("Website", "/web"), ("App", "/app")]),
    sidegroup("Team", [sideitem("Ada").avatar().dot("green"), sideitem("Alan").avatar()]).collapsible(),
])
sidebar!(search, pins, resize, collapse, recent: 3, hotkey: "mod+b", find_key: "/", remember: "side", items: rows())
sidebar!(dual, items: [sideitem("Work").icon(icons::folder()).rows([("Board", "/board"), ("Plan", "/plan")])])
```

From 768px up it stands beside your page. On a phone it folds under a menu button, or opens as a `drawer` or a `sheet`. The
page's own address marks the current link. The branch it is in opens by itself when you give `current:`, or when the sidebar
runs in the browser. `collapse` shrinks it to icons, each with a tooltip or a flying list of what is inside.

Links, branches, collapsing, the phone menu and both menus work with no WebAssembly; search,
favourites, recent, resizing, shortcuts, `remember:` and callbacks need it, and only a sidebar that uses one of them loads it.

Leaving out a link, `disabled` and `locked` are not permissions: the server must check who may open a page.

| | Words and settings |
| :--- | :--- |
| Rows | `navlink!` and `navgroup!` as children, `items:` and `last:` (at the bottom) with `sideitem` `sidegroup` `sideline`, a plain text, or `("Name", "/address")` |
| `sideitem` | `.href` `.id` `.icon` `.photo` `.avatar` `.text` `.badge` `.count` `.keys` `.color` `.dot` `.pulse` `.meter` `.fresh` `.external` `.disabled` `.locked` `.active` `.words` (more to search for) |
| Inside a row | `.rows` `.open`, `.action` (tells `onaction:`) `.action_link` |
| `sidegroup` | `.collapsible` `.closed` `.limit` `.icon` `.badge` `.action` |
| Head and foot | `brand:` `brand_text:` `logo:` `home:`, `spaces:` `space:`, `user:` `user_text:` `user_photo:` `user_href:` `user_menu:`, your own in `head:` `foot:` |
| Width | `collapse` `mini` `rail` `peek` `collapsed:` (a `State<bool>`), `resize` `width:` `min:` `max:` |
| Finding | `search` `placeholder:` `empty:`, `pins` `pinned:`, `recent:` |
| Keys | `hotkey:` collapses, `find_key:` searches |
| Place | `sticky` `tall` `right` `floating` `inset`, `dual` (icons and a panel), `drawer` `sheet` on phones |
| Look | `edge`, `soft` `outline` `shadow` `glass` `solid` `gradient`, `aurora` `neon` `clay` `paper` `terminal`, colors, `xs` to `xl`, corners |
| Tells you | `onpick:` `onaction:` `onspace:` `oncollapse:` `onresize:` `onpins:` |
| More | `current:` `remember:` `loading` `label:` `lang:` (15 languages), `class:` `list_class:` `item_class:` `menu_class:` |
| `navgroup!` | `collapsible` `closed` `icon:` `badge:` `action:` `limit:` `more:` `less:` `title_class:` |
## Bottom navigation

```rust
tabbar!(navlink!("Home", "/", icon: icons::house()), navlink!("Search", "/search", icon: icons::search()))
tabbar!(primary, floating, hide, items: [("Home", "/", icons::house()), ("Orders", "/orders", icons::package()), ("Me", "/me", icons::user())])
tabbar!(violet, bind: tab, action: tabitem("Create").icon(icons::plus()), actions: [tabitem("Photo").icon(icons::camera()).href("/new/photo"), tabitem("Note").icon(icons::pencil()).run(move || note())],
    items: [tabitem("Home").icon(icons::house()), tabitem("Chat").icon(icons::message_circle()).badge(12).says("12 unread")])
tabbar!(dock, items: [tabitem("Mail").icon(icons::mail()).color("sky").badge(3), tabitem("Photos").icon(icons::image()).color("rose")])
```

One mark glides from tab to tab. Links find the current page from the address by themselves; tabs without an address follow `bind:`
(`usize`, `String`, or an `Option` of them). The bar, the sheet and the action fan are links, buttons and the browser's own popover,
so they work before the page is live. It shows on phones only, unless you add `always`, `dock` or `rail`.

| | Words and settings |
| :--- | :--- |
| Tabs | `navlink!` children, or `items:` from `tabitem`, a name, `(name, address)` or `(name, address, icon)` |
| `tabitem(name)` | `.id` `.href` `.external` `.icon` `.on_icon` (when current) `.badge` (over 99 is `99+`, 0 is hidden) `.dot` `.says` (for screen readers) `.avatar` `.photo` `.color` `.progress` `.loading` `.disabled` `.why` `.active` `.run` `.hold` `.hint` |
| Place | `floating`, `dock` (grows under the pointer), `rail` (a side bar from 768px), `always` |
| The mark | `mark:` `pill` `fill` `line` `dot` `beam` `swell` `none`, `animate:` `pop` `hop` `tilt` `flip` `none`, `labels:` `all` `active` `beside` `none` |
| More room | `action:` with `actions:` (up to five fan out, more make a grid), `max:` with `more:` (the rest go into a sheet), `beside:` one round button next to the bar, `above:` anything on top of the tabs |
| Behaviour | `hide` or `shrink` while scrolling down, `away:` to do it yourself, `typing` steps aside for the phone keyboard, `hold` turns on the menus of `.hold`, `numbers` for Alt+1 to 9, `to_top`, `haptic`, `sound` |
| Answers | `bind:` `onpick:` (the id) `remember:` (only for tabs without an address) |
| Look | colors, `xs` to `xl`, corners, `solid` `gradient` `soft` `outline` `ghost`, `glow` `neon` `aurora` `clay` `raised` `crystal` `terminal` |
| Words and classes | `label:` `lang:` (15 languages), `class:` `list_class:` `item_class:` |

Leave room at the end of the page (`pb-20 md:pb-0`), so that the bar never covers the last lines.

## Tabs

```rust
tabs!(labels: ["Overview", "Settings"], p!["What it is."], p!["How to set it up."])
tabs!(boxed, violet, animate: "slide", swipe, remember: "mail", items: [
    tabitem("Inbox").icon(icons::inbox()).badge(3), tabitem("Sent").icon(icons::send()), tabitem("Trash").why("Admins only"),
], p!["Three new."], p!["All sent."], p!["Empty."])
tabs!(folder, closable, bind: open, items: files, onclose: move |id| shut(id), onadd: move || add(), {panels})
tabs!(label: "Account", items: [tabitem("Profile").href("/me"), tabitem("Billing").href("/billing")])
```

One mark glides from tab to tab. Each tab is a hidden radio button, so tabs switch before the page is live, and without WebAssembly
when no live setting is used. Tabs with an address are links, and find the current page by themselves.

| | Words and settings |
| :--- | :--- |
| Tabs | `labels:`, or `items:` from `tabitem`: `.icon` `.on_icon` `.badge` `.dot` `.hint` `.avatar` `.photo` `.color` `.progress` `.loading` `.disabled` `.why` `.href` `.run` |
| Style | `line` `pills` `boxed` `folder`, `outline` `dashed` `glass` `gradient` `ghost`, and `glow` `neon` `aurora` `clay` `raised` `crystal` `terminal` |
| The mark | `mark:` `fill` `line` `dot` `beam` `none` |
| Panels | `animate:` `fade` `slide` `rise` `zoom` `blur` `flip` `wipe` `none`, `steady` keeps the height of the tallest panel |
| Place | `vertical`, `side:` `left` `right` `bottom`, `align:` `center` `end`, `full`, `wrap`, `sticky`, `arrows` |
| Words on the tabs | `icons` (icons only), `compact` (only the open tab shows its words), `stacked` (icon on top) |
| Live | `swipe`, `numbers` for Alt+1 to 9, `autoplay:` seconds, `remember:` a name, `address:` a name in the web address, `haptic`, `sound` |
| Open and close | `closable` with `onclose:` (the id), `onadd:` with `add:` its label |
| Answers | `bind:` (`usize`, `String`, or an `Option` of them), `onpick:` (the id), `value:` the tab open at first |
| Around | `start:` and `end:` anything beside the tabs |
| Words and classes | `label:` `lang:` (15 languages), `class:` `list_class:` `tab_class:` `panel_class:` |

## Accordions

```rust
accordion!(fold!("What is otttter?", text: "A Rust web framework."), fold!("Is it free?", open, p!["Yes."]))
accordion!(single, value: 0, items: [("Is it free?", "Yes."), ("Does it scale?", "Yes.")])
accordion!(search, expand, title: "Help", level: 3, anchors, schema, items: questions)
accordion!(checklist, remember: "setup", items: [foldrow("Add a photo").id("photo").note("1 minute").text("Show your face.")])
accordion!(numbered, items: [foldrow("Install").rows([("On a Mac", "One line."), ("On Windows", "One line.")])])
accordion!(single, bind: at, items: steps)
```

Sections are the browser's own `<details>`: they open, close and move smoothly before the page is live, the browser's find in
page opens them, and a link to an `id` under `anchors` opens the right one. Only search, `expand`, `arrows`, `checklist`,
`helpful`, `show:`, `remember:`, `bind:` and the callbacks need WebAssembly.

An accordion with one of those keeps a state: in a loop or an `if`, put it in a component of its own. `remember:` writes the ids
of the open and finished sections to this browser, so do not put anything secret in an id.

| | Words and settings |
| :--- | :--- |
| Sections | `fold!` with content or `text:`, or `items:` with pairs, `foldrow` and `foldtitle` |
| A section | `note:` `icon:` `badge:` `end:` `picture:` `alt:` `actions:` `mark:` `value:` `group:` `open` `disabled` `why:` `busy` `anchor`; the same as methods on `foldrow`, and `.rows([…])` for sections inside |
| What is open | `single`, `value:`, `bind:` (`Option<usize>`, `Option<String>`, `String`, `Vec<String>`), `open:` on one `fold!`, `change:` `onopen:` `remember:` |
| Tools | `search` `placeholder:` `expand` `arrows` `show:` `helpful` `vote:` `thanks:` `onvote:` |
| Steps | `checklist` `done:` `ondone:`, `numbered` `numbers:` (`1` `01` `a` `A` `i` `I`), `timeline` |
| Layout | `separate` `lift` `flush` `columns:` `stage` `bar` `tiles` `left` `sticky` `peek`, `mark:` (`chevron` `plus` `cross` `caret` `arrow` `none`) |
| Skins | `neon` `aurora` `clay` `crystal` `terminal` `paper` |
| For readers and search | `title:` `text:` `label:` `level:` `anchors` `schema` `lang:` (15 languages) |
| States | `loading:` `empty:` |
| Classes | `class:` `item_class:` `title_class:`; on a fold also `summary_class:` `body_class:` `icon_class:` |
## Breadcrumbs

```rust
crumbs!(items: ["Home", "Docs", "Button"], hrefs: ["/", "/docs"])
crumbs!(path: "/docs/ui/date-picker", names: [("ui", "Components")], home, seo)
crumbs!(items: [
    crumb("Acme").avatar("").menu([crumb("Acme"), crumb("Birch").href("/birch")]),
    crumb("Website").href("/web").icon(icons::folder()),
    crumb("Reports").badge(4),
], slash, raised)
crumbs!(items: folders.get(), max: 3, onpick: move |name: String| open(name))
```

The last level is the current page. With more than three levels, phones show the first, a menu and the last; `max:` does the same
everywhere. A level with `.menu(…)` opens the pages beside it. Links and menus are HTML and CSS: they work before WebAssembly has
started. `copy`, `edit`, `here`, `keys` and the callbacks need it. An address such as `javascript:` is refused, and a path typed
into `edit` never leaves your site.

| `crumbs!` | Words and settings |
| :--- | :--- |
| Levels | `items:` with `hrefs:`, `path:`, `here`, `names:`, `link_last` |
| One level | `crumb("…")` with `.href` `.id` `.icon` `.avatar` `.photo` `.dot` `.badge` `.title` `.disabled` `.menu`, in a menu also `.text` `.on` |
| Room | `max:` `cut:` `middle` `wrap` `scroll` `fit` `back` `back_only` `full` `sticky` |
| Marks | `chevron` `slash` `dot` `arrow` `caret` `pipe` `dash`, `sep:` |
| Look | `home` `icon:` `boxed`, `pills` `ribbon` `metro` `bar`, `neon` `terminal` `aurora` `clay` `crystal`, all looks, colors, sizes and corners |
| Tools | `copy` `copy:` `edit` `keys` `start:` `end:` |
| Tells you | `onpick:` `onpath:` |
| States | `loading` `loading:` |
| Words | `label:`, `lang:` (15 languages), `seo` |
| Classes | `class:` `link_class:` `current_class:` `sep_class:` `panel_class:` |
## Pagination

```rust
pager!(page: 3, pages: 12, href: "/blog?page=")
pager!(bind: page, bind_size: rows, sizes: [10, 20, 50], total: 300, range, what: "orders", jump, split)
pager!(bind: loaded, total: 80, per: 8, infinite, auto: 3, loading: busy.get(), failed: problem.get(), onmore: move || load(), onretry: move || load())
pager!(cursor, before: page.before, after: page.after, href: "/events?cursor={}")
pager!(cards, here: "/docs/usage", items: [("Install", "/docs/install"), ("Usage", "/docs/usage"), ("Themes", "/docs/themes")])
```

Without `bind:` or a callback everything is a real link with `rel="prev"` and `rel="next"`; the size menu and the jump box are plain HTML,
so they work before WebAssembly has started. Addresses such as `javascript:` are refused. The server must still check the page and the size it
gets. Changing the size keeps the first row in view. Totals of billions never overflow.

`infinite` uses CSS scroll timelines. Browsers without them show the button. A pager with a setting beyond plain links keeps state,
so do not put it behind an `if` that changes: hide it instead, or give it `disabled`.

| `pager!` | Words and settings |
| :--- | :--- |
| Form | numbers, or `simple` `dots` `progress` `compact` `scrub` `cards` `more` `infinite` `cursor` |
| How many | `pages:`, or `total:` with `per:`; `siblings:` `ends:` |
| Where | `bind:` `page:` `href:` with `{}` and `{size}`, `here:`, `items:` with `pageitem(name, address)` |
| Beside it | `edges` `jump` `hotkey:` `leap` `back` `sizes:` `bind_size:` `range` `what:` `summary:` `named` `prev:` `next:` |
| Pages | `off:` `marks:` |
| States | `loading:` `failed:` `disabled:`, `auto:` |
| Keeps | `address` `param:` `remember:` `top:` |
| Keys and feel | `keys` (never while someone types) `haptic` `sound` |
| Tells you | `change:` `onsize:` `onturn:` `onmore:` `onretry:` |
| Look | `split` `sticky` `full` `spaced`, all looks, and `glow` `neon` `aurora` `holo` `clay` `raised` `cyber` `crystal` `terminal` `sketch` |
| Words | `label:`, `lang:` (15 languages) |
| Classes | `class:` `item_class:` |
## Steps

```rust
steps!(items: ["Cart", "Shipping", "Pay"], current: 1)
steps!(vertical, success, current: 2, carrier: icons::truck(),
    items: [["Ordered", "We have it", "Mon 9:12"], ["Packed", "", "Mon 16:40"], ["On its way", "Leaves the depot", "Tue 8:05"], ["Delivered"]])
steps!(items: [stepitem("Build").done(), stepitem("Tests").error("2 of 48 failed"), stepitem("Deploy")])
steps!(items: [stepitem("Account").href("/new"), stepitem("Team").href("/new/team")])
steps!(wizard, primary, remember: "sign-up", onfinish: move || send(),
    check: move |step| if step == 0 && name.get().is_empty() { "Write your name first" } else { "" },
    items: [
        stepitem("Name").body(field!("Name", bind: name)),
        stepitem("Team").optional().body(field!("Team", bind: team)),
        stepitem("Look again").next("Create account").body(p!["All good?"]),
    ])
```

`current:` counts from 0; the number of steps means that all are done. `bind:` follows a `State<usize>` instead.
Without either, the steps read it from the states you give them, or from their links: the step whose `href` is the page
on screen is the current one, and that needs no WebAssembly.

| `steps!` | Words and settings |
| :--- | :--- |
| Layout | a row, `vertical` `inline` `bar` `arrows` `cards` `ring`, `dots`, `scroll`, `boxed` |
| On phones | `phone:` `"short"` `"ring"` `"vertical"` `"scroll"` `"same"`; long rows become short by themselves |
| Around it | `title:` `text:` `count` `percent`, minutes left when steps have `.minutes(…)` |
| Steps | `items:` words, `["title", "text", "time"]` or `stepitem(…)`; `notes:` `times:` `states:` as lists; `carrier:` a picture that travels on the line; `unfold` shows the small steps of all |
| Moving | `clickable` (any step), `linear` (only as far as you have come), `wizard` (panels with Back and Next) |
| Wizard | `check:` says what is missing, `wait` leaves the step to you, `loading:` `error:`, `back:` `next:` `skip:` `finish:` `again:` for the words, `thanks:` at the end, `remember:` |
| Tells you | `change:` `onnext:` `onskip:` `onfinish:` |
| Looks | any color, `soft` `outline` `ghost` `link` `gradient` `glow` `glass` `raised` `dashed`, `neon` `aurora` `clay` `crystal` `holo` `terminal` `paper`, sizes and corners, `pulse` |
| Words | `label:` `lang:` (15 languages) |
| Classes | `class:` `mark_class:` `title_class:` `text_class:` `line_class:` `list_class:` `item_class:` `panel_class:` |

`stepitem("Title")` has `.text` `.time` `.badge` `.icon` `.color` `.href` `.minutes` `.progress(40)` `.steps([…])` `.steps_at(1)`
`.next("Pay")` `.optional()` `.disabled(true)` `.ready(false)` `.body(…)` and the states `.done()` `.now()` `.error("why")`
`.warning("why")` `.skipped()` `.loading()` `.state("done")`.

`clickable`, `linear`, `wizard` and `remember:` keep state, so they do not stand inside an `if` or a loop. `remember:` stores the
step numbers, never what people typed. The check in a wizard helps people; it is not a permission: the server must check again.
## Tables of contents

```rust
toc!(items: ["Intro", "Usage"], hrefs: ["#intro", "#usage"])
toc!(spy, progress, percent, items: [("Install", "#install", 1), ("With cargo", "#cargo", 2)])
toc!(spy, collapse, markdown: GUIDE)
toc!(inline, pills, from: &mut post)
toc!(spy, trail, scroller: "box", minutes: 6, items: chapters)
toc!(folds, search, share, items: [tocitem("Guides").icon(icons::book_open()), tocitem("Routing").level(2).badge("New")])
toc!(spy, phone: "bar", offset: 64, items: chapters)
```

A plain list is links and CSS. `spy` marks the heading being read, from the very first to the very last one. The mark glides along a
line that steps in with each level. `markdown:` makes the same anchors as `prose!(markdown: …, anchors)`; `from:` reads the headings of a
`Node` and gives an id to those without one. Rows must be in the order of the page.

`spy`, `folds`, `folded`, `search`, `share`, `keys`, `phone:`, `compact`, `scroller:`, `remember:`, `onpart:` and `onread:` keep state,
so such a list cannot sit inside an `if` or a loop. `spy` measures up to 150 headings.

| `toc!` | Words and settings |
| :--- | :--- |
| Rows | `items:` `hrefs:` `levels:`, `tocitem("…")` with `.href` `.level` `.icon` `.badge` `.minutes` `.disabled`, `markdown:`, `from:` |
| Where you are | `spy`, `active:`, `bind:`, `of:` an article, `scroller:` a box, `offset:` `line:` |
| Progress | `progress` `percent` `trail`, `minutes:` `words:` `speed:`, `remember:` |
| Long lists | `collapse` `folds` `folded` `search` `numbered` `page_size:` |
| Shapes | `pills` `dots` `minimap` `left` |
| Place | sticky from 1024px, `inline`, `phone: "bar"` or `"button"`, `compact` |
| Extras | `share` `top` `keys`, your own children under the list |
| Tells you | `onpart:` `onread:` `onpick:` |
| Look | `xs` to `xl`, colors, corners, `soft` `outline` `dashed` `glass` `raised` `glow` `gradient`, `neon` `aurora` `clay` `crystal` |
| Words | `title:` `label:`, `lang:` (15 languages) |
| Classes | `class:` `link_class:` `title_class:` `list_class:` `card_class:` |
## Skip links

```rust
skiplink!()
skiplink!("Skip to the posts", to: "posts", offset: 72, smooth)
skiplink!(items: ["main", "search", "toc", "footer"], center, auto)
skiplink!(items: [skipto("results").text("Results").hint(24).icon(icons::search()), skipto("/help").text("Get help")], menu, enter, hotkey: "alt+0")
main![id: "main", tabindex: "-1", children]
```

| For | Settings |
| :--- | :--- |
| Where to | `to:` an id (`"main"` unless you say) or an address, `items:` ids, `("id", "Words")` pairs or `skipto("id").text().icon().hint()` |
| Several | a bar, or `menu` for a list; `auto` shows only the places this page has |
| Place | `left` `center` `right` `bottom` `wide`, `inline` (in the page once reached), `shown` (always there) |
| Landing | a ring in your color, `quiet` turns it off; `offset:` room for a fixed header in pixels; `smooth` |
| Appears | `motion:` `"slide"` `"pop"` `"fade"` `"unfold"` |
| Keys | `enter` draws the key, `hotkey: "alt+0"` brings the link up from anywhere (it needs a held key) |
| Tells you | `onskip: \|id\| …` |
| Look | every color, look, size and corner, `neon` `aurora` `clay` `crystal`, `icon:` |
| Words | `label:`, `lang:` (15 languages) |
| Classes | `class:` `item_class:` |

A skip link is a real link and some CSS, so it works before any code has loaded. Only `hotkey:` and `onskip:` need
WebAssembly. Give the target `tabindex: "-1"`: then the keyboard focus itself lands there, and the ring shows each time.
A parent with `transform` or `filter` holds a fixed link inside itself, so write it first in your layout.
## Menubars

```rust
menubar!(barmenu!("File", item!("New", keys: "⌘N"), submenu!("Recent", item!("notes.txt"))), barmenu!("Edit", item!("Undo", keys: "⌘Z")))
menubar!(letters, live, hotkey: "f10", barmenu!("File", item!("Save", keys: "mod+shift+s", onclick: move || save())), barmenu!("View", item!("Sidebar", switch: open.get(), onclick: move || open.flip())))
menubar!(mac, search, title: "Notes.txt", edited, status: "Saving", busy, end: btn!("Share", sm), barmenu!("File", item!("Rename")), barmenu!("Edit", item!("Undo")))
menubar!(items: [barset("File", [menurow("New").id("new"), menuline(), menurow("Quit").danger()]), barlink("Help", "/help")], onpick: move |id: String| run(id))
```

The menus are the browser's own popovers, so a plain bar opens with no WebAssembly. In a live page it behaves like a desktop bar:
once one menu is open, moving the mouse opens its neighbours, ArrowLeft and ArrowRight walk from menu to menu, a letter jumps, and
Tab leaves. A bar with many entries folds into one menu on a phone; `scroll` keeps it whole.

`live` makes every shortcut in the menus work on the page. Shortcuts and letters wait while somebody types or a dialog is open. The
browser still does its own thing for keys like `mod+s`, and some browsers keep a few Alt letters, so choose keys that are free. Do not
write `live` on the items as well. A menu is not a permission: the server must check again.

| | Words and settings |
| :--- | :--- |
| `menubar!` | `label:` `id:` `class:` `lang:`, `items:` with `barset` and `barlink`, `onpick:` |
| Keyboard | `letters` (Alt and a letter), `live` (the shortcuts work), `typing` (with Ctrl or ⌘, even in a field), `hotkey:` (moves to the bar) |
| Search | `search`, `placeholder:` `keys:` `remember:` |
| App window | `title:` `edited` `status:` `busy` `start:` `end:` `full` |
| Phone | folds by itself, `collapse` always folds, `scroll` never does |
| Look | colors, `solid` `soft` `ghost` `outline` `raised` `glow` `glass` `gradient`, `xs` to `xl`, corners, `plain` |
| Skins | `mac` `windows` `code` `neon` `terminal` `paper` `clay` `aurora` |
| `barmenu!` | `icon:` `icon_only` `badge:` `letter:` `disabled` `href:`, `items:` `onpick:`, `open:`, `header:` `footer:` `trigger:` |
| Its menu | `start` `center` `end` `top` `bottom`, `wide` `fit` `dense` `sheet` `stay`, `trigger_class:` `panel_class:` |
| `barset(name, rows)` | `.icon()` `.icon_only()` `.letter()` `.badge()` `.disabled()` `.wide()` |
## Mega menus

```rust
megamenu!("Products", megalink!("Analytics", "/analytics", icon: icons::chart_bar(), text: "See your traffic"), megalink!("Automation", "/automation"))
megamenu!("Solutions", sheet, sets: [megaset("By team", [("Marketing", "/marketing"), ("Support", "/support")]), megaset("By size", [("Startups", "/startups")])])
megamenu!("Docs", search, tabs: [megatab("Learn").items([("Guides", "/guides")]), megatab("Build").items([("Command line", "/cli")])])
megamenu!("Acme", dim, brand: logo(), end: btn!("Sign in", sm), menus: [
    megaentry("Products").items([megarow("Analytics", "/analytics").text("See your traffic")]).cards([megacard("Spring edition", "/spring").picture("/spring.avif")]),
    megaentry("Pricing").href("/pricing"),
])
```

One `megamenu!` is a button and a panel. The panel is the browser's own popover: it opens before the page is live, and Escape or a
click outside closes it. With `menus:` it is a whole bar: one surface glides and resizes between the entries, waits while the pointer
travels to a link, and on a phone the entries fold inside a sheet. The link of the current page is marked by itself; give `here:` to
have the server mark it too.

With `open:` or `by: "hover"` the panel is drawn in place, so a parent with a `transform` or a `filter` can cut it. A menu keeps a
name and a state: in a loop or an `if`, put it in a component of its own. It does not remember which panel was open. `javascript:` and
`data:` addresses are refused. A locked link is not a permission: the server must check again.

| | Words and settings |
| :--- | :--- |
| `megamenu!` | `label:` `icon:` `trigger:`, `cols:` `featured:` `footer:`, `open:` `id:` `here:` `lang:` (15 languages) |
| From data | `items:` with `megarow`, `sets:` with `megaset`, `tabs:` with `megatab`, `cards:` with `megacard`, `actions:` |
| A whole bar | `menus:` with `megaentry`, `brand:` `end:`, `dim` `plain`, `onopen:` |
| Place and form | `start` `center` `end`, `full` `sheet` `inline`, `by: "hover"` or `by: "click"` |
| Search | `search` `placeholder:` `empty:` |
| Tells you | `onpick:` the address of the link; `onopen:` the entry (with `menus:` or `open:`) |
| Material | `glass` `aurora` `neon` `terminal` `paper` `clay` |
| Classes | `class:` `trigger_class:` `panel_class:` `grid_class:` `featured_class:` |
| `megalink!` | `icon:` `tile:` `icon_class:` `text:` `badge:` `end:`, `picture:` `alt:` `eyebrow:` `action:` `card`, `new` `external` `target:` `active` `current:` `disabled` `why:` |

## Codes and PINs

```rust
otp!("Code", groups: "3-3", bind: code, done: move |code| send(code))
otp!("Code", check: |code| if code == "123456" { "" } else { "That code is not right" }, attempts: 3, lock: 30)
otp!("Code", length: 4, status: told.get(), scan, done: move |code| ask_server(code))
otp!("Code", expires: 120, resend: move |way| send_again(way), resend_after: 30, channels: ["sms", "email", "app"], sent_to: "•••• 42")
otp!("PIN", length: 4, dots, mask, peek, keypad, shuffle, center)
otp!("New PIN", length: 4, mask_after: 500, confirm, strength, strong, done: move |pin| save(pin))
```

| For | Settings |
| --- | --- |
| Boxes | `length:` `groups: "4-4-4"` `separator:` `joined` `circles` `underline` `dots` `capsule` `ticket` `serial` `big` `center` |
| What is kept | `letters` `alpha` `hex` `only: "ACD349"` `cased` `prefix: "G-"` `placeholder:` |
| Hiding | `mask` `peek` `mask_after: 700` |
| Checking | `check:` `wait:` `done:` `button:` `submit`, or your own answer in `status:` (`"checking"` `"good"` `"wrong"` `"locked"` `"expired"`), `good:` `loading` `scan` `morph` `keep` |
| Tries and time | `attempts:` `lock:` `expires:` `timer: "ring"` `"bar"` `"text"` `expired:` |
| A new code | `resend:` `resend_after:` `channels:` `channel:` `onchannel:` `sent_to:` `edit:` |
| PINs | `keypad` `shuffle` `unlock:` `unlock_icon:` `confirm` `strength` `strong` |
| Motion and feel | `motion: "pop"` `"flip"` `"drop"` `"slide"` `"blur"` `"spin"` `"zoom"` `"fade"` `"none"`, `haptic` `sound` |
| Skins | `glow` `neon` `beam` `aurora` `holo` `cyber` `clay` `crystal` `orbit`, and every style, color, size and corner |

Pasting a whole message such as "Your code is 123 456" finds the code. Tries and locks in the browser help people; your server has to count them too. An `otp!` keeps state, so it cannot sit inside an `if` or a loop.

## Toggles, copy buttons and back to top

```rust
toggle!("Like", icon: icons::heart(), count: 128, fill, party, rose)
toggle!("Follow", on_text: "Following", tick, sweep, primary, remember: "follow")
toggles!(label: "Billing", options: ["Monthly", "Yearly"], value: ["Yearly"], glide, tray, solid, primary)
toggles!(label: "Days", options: ["Mon", "Tue", "Wed"], merge, paint, max: 2)
copybtn!(names: ["npm", "bun"], texts: ["npm i rocket", "bun add rocket"], prompt: "$", remember: "tool")
copybtn!("key_demo_123456", secret, tail: 4)
backtop!(primary, smooth, ring, percent, hide_end)
```

| | Words and settings |
| :--- | :--- |
| Turning on (`toggle!`, `toggles!`) | `sweep` `rise` `wipe` `trace` `halo` `party` `tick` `line` `led` `keycap` `switch` `card` `on_motion: "pop"` |
| `toggle!` | `on_text:` `on_icon:` `on_tip:` `count:` `sub:` `badge:` `tip:` `off_after: 8` `remember:` `name:` `value:` `hotkey:` `hold:` `confirm:` `cooldown:` and the effects of `btn!` |
| `toggles!` choices | `one` `glide` `min: 1` `max: 3` `paint` `merge` `all: "All"` `clear` `counter` `off: ["Sun"]` `keys: "alt"` `remember:` |
| `toggles!` frame | `tray` `glass` `floating` `joined` `bare` `chips` `card` `columns: 3` `gap: 8` `vertical` `full` `subs:` `badges:` `tips:` |
| `copybtn!` box | `inline` `names:` `texts:` `title:` `prompt:` `block` `numbers` `terminal` `secret` `tail: 4` `whole` `download: "a.txt"` |
| `copybtn!` button | `link: ""` `bubble` `hotkey:` `failed:`, `party` `sweep` `trace` … once copied, and the effects of `btn!` |
| `backtop!` | `ring` `percent` `level` `after: 600` `hide_end` `offset:` `raise:` `edge` `inline` `down: "#end"` `zoom` `expand` and the effects of `btn!` |

`backtop!` is a plain link and keeps no state. The other three do, so they cannot sit inside an `if` or a loop.

## State

Interactive components keep their own state when they need it: the password eye, the clear button, table sorting,
the tag list and the picked option. They can also connect to yours with `bind: some_state`.

`datatable!` with more than 500 rows shows 100 at a time once the page runs in the browser. Sorting and searching
still cover every row, and your own `tr!` rows come after the last one, on the last page. A page that does not run in
the browser keeps all rows. `page_size: 50` sets the rows per page, also in the first HTML, and needs a page that runs
in the browser. `page_size: 0` always draws every row. `combo!` with more than 500 options draws the first 200 matches
and asks to type more.

`selectbox!` and `multiselect!` with more than 500 options get a search box in the list, and draw the first 200 matches.
The search covers every option. What is picked is always in the box and sent with the form, also when it is not in the
part that is drawn. More than 500 chosen values show 200 chips and how many more there are. `page_size: 50` sets how
many options are drawn, `page_size: 0` always draws them all.

`multiselect!` grows with one word at a time:

```rust
multiselect!("Reviewers", kind: "people", options: team, find, all, apply, bind: reviewers)
multiselect!("Labels", kind: "label", make, undo, options: ["bug", "docs"])
multiselect!("Pizza", open, amounts, options: ["Cheese", "Basil"], max: 6)
multiselect!("Regions", tree, open, options: ["Europe/Paris", "Asia/Tokyo"])
multiselect!("Order", ranked, options: ["Speed", "Price"], change: move |all: Vec<String>| save(all))
```

`listing!` and `tree!` always hold every entry, unless you set a `page_size`. With more than 500 entries the browser
skips the layout of what is out of view; `page_size: 0` turns that off. `listing!(items: names, page_size: 100)` shows
100 items at a time. `tree!(files, page_size: 200)` with more than 200 entries starts with its branches closed, draws a
branch when it is opened, and shows 200 entries of it at a time. With a `page_size` above 0 they keep state, so they
need a page that runs in the browser, and like `state()` they cannot sit inside an `if` or a loop.

`gallery!`, `compare!` and `kanban!` with more than 500 entries draw 100 at a time once the page runs in the browser;
in `kanban!` each lane does so on its own and gets a button for more. `checkgroup!`, `radios!`, `timeline!`, `facts!`
and `toc!` hold every entry, and with more than 500 the browser skips the layout of what is out of view. For all of
them `page_size: 100` shows pages of 100, also in the first HTML, and `page_size: 0` draws everything. What is ticked
or picked on another page is still sent with the form. A `timeline!`, `facts!` or `toc!` with a `page_size` above 0
keeps state, so like `state()` it cannot sit inside an `if` or a loop.

Charts draw at most 600 points, `scatter!` 2,000, `donut!`, `pie!` and `treemap!` 500 parts and `heatmap!` 5,000 cells.
What is left out never holds a peak: every series keeps its highest and lowest points, first and last point and events.
Averages, trends and the CSV use all your data, `candles!` joins neighbours, and small parts become "Other".
`limit: 200` sets another number and `limit: 0` draws everything.

Write `disabled`, `required` or `readonly`, or let a value decide: `disabled: busy.get()`.
Fields, selects and `datatable!` take `loading: busy.get()`, and fields, selects, groups of choices, uploads and tags take an `error`.
Lists take `empty`. A component with a heading takes `level: 2` to fit the headings around it.

Overlays (modal, drawer, popover, dropdown, tooltip) use the browser's native popover, so they open with no code at
all; give them `open: shown` to control them yourself. Every picker (select, multi-select, combobox, date, date range,
time, color) is the library's own styled panel with keyboard support. Nothing opens a native browser popup.

## Components

| Group | Macros |
| :--- | :--- |
| Actions | `btn!` `iconbtn!` `btns!` `linkto!` `fab!` `fabitem!` `toggle!` `toggles!` `copybtn!` `backtop!` |
| Forms | `field!` `password!` `searchbox!` `textbox!` `stepper!` `steppair!` `stepgroup!` `otp!` `selectbox!` `multiselect!` `combo!` `check!` `checkgroup!` `radios!` `switch!` `segment!` `slider!` `range!` `stars!` `upload!` `swatch!` `tags!` `datepick!` `daterange!` `timepick!` `calendar!` `formset!` `authcard!` |
| Data display | `badge!` `chip!` `dot!` `avatar!` `avatars!` `user!` `users!` `card!` `cards!` `stat!` `feature!` `features!` `pricing!` `plans!` `testimonial!` `testimonials!` `datatable!` `timeline!` `facts!` `keys!` `codeblock!` `snippet!` `tree!` `listing!` `gallery!` `lightbox!` `player!` `kanban!` `lane!` |
| Typography | `heading!` `quote!` `gradient!` `highlight!` `typewriter!` `marquee!` `photo!` `divider!` `prose!` |
| Feedback | `alert!` `errors!` `banner!` `callout!` `toast!` `toaster!` `progressbar!` `gauge!` `spinner!` `skeleton!` `empty!` `loader!` `readbar!` `result!` |
| Overlays | `modal!` `drawer!` `confirm!` `pop!` `dropdown!` `item!` `submenu!` `menugroup!` `sep!` `menulabel!` `tip!` `hovercard!` `command!` `close!` `ctxmenu!` `inbox!` `notif!` `kbdhelp!` |
| Overlays | `modal!` `drawer!` `confirm!` `pop!` `dropdown!` `item!` `sep!` `menulabel!` `tip!` `tipgroup!` `hovercard!` `command!` `close!` `ctxmenu!` `inbox!` `notif!` `kbdhelp!` |
| Navigation | `tabs!` `accordion!` `fold!` `crumbs!` `pager!` `steps!` `navbar!` `navlink!` `navmenu!` `sidebar!` `navgroup!` `tabbar!` `toc!` `skiplink!` `menubar!` `barmenu!` `megamenu!` `megalink!` |
| Layout | `stack!` `row!` `grid!` `container!` `center!` `spacer!` `ratio!` `hero!` `scroller!` `carousel!` `slide!` `appshell!` `split!` |
| Sections | `block!` `cta!` `logos!` `faq!` `sitefooter!` `links!` `newsletter!` `member!` `team!` `bento!` `tile!` `compare!` `post!` `countdown!` `howto!` `contact!` `stats!` `quotes!` |
| Commerce | `product!` `price!` `cartitem!` `checkout!` `variant!` `productshots!` `review!` `reviews!` `shipping!` `payment!` |
| Charts | `spark!` `barchart!` `linechart!` `areachart!` `chart!` `scatter!` `candles!` `radar!` `funnel!` `treemap!` `bullet!` `donut!` `pie!` `heatmap!` |

Every component's words and settings, with live examples, are on [otttter.com](https://otttter.com/package/otttter-components).

Icons come from [otttter-icon](https://otttter.com/package/otttter-icon), the only dependency, and are re-exported
as `otttter_components::icons`.

## Good to know

- The macros expand into otttter's own tags in your page, so the crate depends on nothing but `otttter-icon`.
- A component with something to do (the password eye, a copy button, `onretry:`, `retry_in:`) needs the page to run in
  the browser. otttter does that by itself, also when such a component is the only live thing on the page. The list is
  in `[package.metadata.otttter.live]` of this package's `Cargo.toml`. A page that only shows things loads no WebAssembly.
- A page that reads the request (`session(…)`, `query(…)`) is made on the server. Give the live part a file of its own
  there, such as `src/components/retry.rs`, and call it from the page. `otttter check` names every button that would
  stay without effect.
- Every class a component can show is in its first render, and state changes only switch attributes. Release builds,
  which keep only the CSS a page uses, therefore style components fully.
- otttter runs one handler per event on an element. Where a component handles a click itself (`toggle!`,
  `copybtn!`, a bound `check!`), add your own logic with `onchange:` or by reading the bound state.

## Develop

| Command | What it does |
| :--- | :--- |
| `cargo clippy` | Checks the code |
| `cargo test` in `check` | Draws every component with the framework beside this folder's parent (`../../otttter`) and checks the HTML |
| `sh check/browser/run.sh` | Builds an app with every component and checks it in Chrome: widths, contrast, long lists |
| `python3 tools/palette.py` | Rewrites `src/palette.rs`, the classes behind every color |

## License

MIT or Apache-2.0, at your choice.
