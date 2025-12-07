//3.2 view: dynamic classes, styles, and attributes
use leptos::mount::mount_to_body;
use leptos::prelude::*;
 #[component]
//Some CSS class names can’t be directly parsed by the view macro, especially if they include a mix of dashes and numbers or other characters. In that case, you can use a tuple syntax: class=("name", value) still directly updates a single class.

// class=("button-20", move || count.get() % 2 == 1)
// The tuple syntax also allows specifying multiple classes under a single condition using an array as the first tuple element.

// class=(["button-20", "rounded"], move || count.get() % 2 == 1)
fn App() -> impl IntoView {    
    let (count, set_count) = signal(0);
    let (_ah, _otl) = signal(("a".to_string(), "b".to_string()));
    let double_count = move || count.get() * 2;

    view! {
        <button 
            on:click=move |_| {
                *set_count.write() += 1;
            } // the class: syntax reactively updates a single class
    // here, we'll set the `red` class when `count` is odd
    class:red=move || count.get() % 2 == 1
    style="position: absolute"
        // and toggle individual CSS properties with `style:`
        style:left=move || format!("{}px", count.get() + 100)
        style:background-color=move || format!("rgb({}, {}, 100)", count.get(), 100)
        style:max-width="400px"
        // Set a CSS variable for stylesheet use
        style=("--columns", move || count.get().to_string())
        >
            "Click me: "
            {count}
        </button>
        <progress
    max="50"
    // signals are functions, so `value=count` and `value=move || count.get()`
    // are interchangeable.
    value=count
/>

<progress
    max="50"
    // we use it once here
    value=double_count
/>
<p>
    "Double Count: "
    // and again here
    {double_count}
</p>
    }
}

fn main() {
    mount_to_body(App);
}