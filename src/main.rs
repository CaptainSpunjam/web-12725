//3BUilding User interfaces//////////////////
//3.3 Components and Props
use leptos::mount::mount_to_body;
 use leptos::prelude::*;
 #[component]
fn ProgressBar(
    #[prop(default = 100)]
    max: u16,
    #[prop(into)]
    progress: Signal<i32>
) -> impl IntoView
{
    view! {
        <progress
            max=max
            value=progress
        />
        <br/>
    }
}

#[component]
fn App() -> impl IntoView {
    let (count, set_count) = signal(0);
    let double_count = move || count.get() * 2;

    view! {
        <button on:click=move |_| *set_count.write() += 1>
            "Click me"
        </button>
        // .into() converts `ReadSignal` to `Signal`
        <ProgressBar progress=count/>
        // use `Signal::derive()` to wrap a derived signal with the `Signal` type
        <ProgressBar progress=Signal::derive(double_count)/>
    }
}
// #[component]
// fn ProgressBar(
//     progress: ReadSignal<i32>
// ) -> impl IntoView {
//     view! {
//         <progress
//             max="50"
//             // now this works
//             value=progress
//         />
//     }
 // }
// optional Props
// Right now the max setting is hard-coded. Let’s take that as a prop too. But let’s make this prop optional. We can do that by annotating it with #[prop(optional)].


// #[component]
// fn ProgressBar(
//     // mark this prop optional
//     // you can specify it or not when you use <ProgressBar/>
//     #[prop(optional, default=100)]
//     max: u16,
//     progress: ReadSignal<i32>
//     // Only works on nightly progress: impl Fn() -> i32 + Send + Sync + 'static
// ) -> impl IntoView {
//     view! {
//         <progress
//             max=max
//             value=progress
//         />
//         // Add a line-break to avoid overlap
//         <br/>
//     }
// }
// //^^^^^^Now, we can use <ProgressBar max=50 progress=count/>, or we can omit max to use the default value (i.e., <ProgressBar progress=count/>)
// #[component]
//     fn App() -> impl IntoView {
//         let (count, set_count) = signal(0);
//         // let double_count = move || count.get() * 2;
//         view! {
//             <button on:click=move |_| *set_count.write() += 1>
//                 "Click me"
//             </button>
//             // <button on:click=move |_| { set_count.update(|n| *n += 1); }>
//             // "Click me"
//             // </button>
//             // now we use our component!
//             <ProgressBar progress=count/>
//             <ProgressBar max=0 progress=count/>
//             <ProgressBar max=2 progress=count/>
//             <ProgressBar progress=count/>
//             // <ProgressBar progress=double_count/>

//         }
//     }

fn main() {
    mount_to_body(App);
}
//3.2 view: dynamic classes, styles, and attributes
// use leptos::mount::mount_to_body;
// use leptos::prelude::*;
//  #[component]
// //Some CSS class names can’t be directly parsed by the view macro, especially if they include a mix of dashes and numbers or other characters. In that case, you can use a tuple syntax: class=("name", value) still directly updates a single class.

// // class=("button-20", move || count.get() % 2 == 1)
// // The tuple syntax also allows specifying multiple classes under a single condition using an array as the first tuple element.

// // class=(["button-20", "rounded"], move || count.get() % 2 == 1)
// fn App() -> impl IntoView {    
//     let (count, set_count) = signal(0);
//     let(_ah, _otl) = signal(("a".to_string(), "b".to_string()));
//     let double_count = move || count.get() * 2;

//     view! {
//         <button 
//             on:click=move |_| {
//                 *set_count.write() += 1;
//             } // the class: syntax reactively updates a single class
//     // here, we'll set the `red` class when `count` is odd
//     class:red=move || count.get() % 2 == 1
//     style="position: absolute"
//         // and toggle individual CSS properties with `style:`
//         style:left=move || format!("{}px", count.get() + 100)
//         style:background-color=move || format!("rgb({}, {}, 100)", count.get(), 100)
//         style:max-width="400px"
//         // Set a CSS variable for stylesheet use
//         style=("--columns", move || count.get().to_string())
//         >
//             "Click me: "
//             {count}
//         </button>
//         <progress
//     max="50"
//     // signals are functions, so `value=count` and `value=move || count.get()`
//     // are interchangeable.
//     value=count
// />

// <progress
//     max="50"
//     // we use it once here
//     value=double_count
// />
// <p>
//     "Double Count: "
//     // and again here
//     {double_count}
// </p>
//     }
// }

// fn main() {
//     mount_to_body(App);
// }
//3.1 A basic component################
// use leptos::mount::mount_to_body;
// use leptos::prelude::*;
// #[component]
// fn App() -> impl IntoView {
//     let (count, set_count) = signal(0);

//     view! {
//         <button
//             on:click=move |_| {
//         *set_count.write() += 1;
//             }
//         >
//             "Click me: "
//             {count}
//         </button>
//         <p>
//             "Double count: "
//             {move || count.get() * 2}
//         </p>
//     }
// }
// fn main() {
//     mount_to_body(App);
// }

//Getting Started//////////////////////
// use leptos::prelude::*;

// fn main() {
//     leptos::mount::mount_to_body(|| view! { <p>"Hello, world!"</p> })
// }