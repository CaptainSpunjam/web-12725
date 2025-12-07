
use leptos::mount::mount_to_body;
 use leptos::prelude::*;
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

#[component]
fn ProgressBar(
    // mark this prop optional
    // you can specify it or not when you use <ProgressBar/>
    #[prop(optional, default=100)]
    max: u16,
    progress: ReadSignal<i32>
    // Only works on nightly progress: impl Fn() -> i32 + Send + Sync + 'static
) -> impl IntoView {
    view! {
        <progress
            max=max
            value=progress
        />
        // Add a line-break to avoid overlap
        <br/>
    }
}
//^^^^^^Now, we can use <ProgressBar max=50 progress=count/>, or we can omit max to use the default value (i.e., <ProgressBar progress=count/>)
#[component]
    fn App() -> impl IntoView {
        let (count, set_count) = signal(0);
        // let double_count = move || count.get() * 2;
        view! {
            <button on:click=move |_| *set_count.write() += 1>
                "Click me"
            </button>
            // <button on:click=move |_| { set_count.update(|n| *n += 1); }>
            // "Click me"
            // </button>
            // now we use our component!
            <ProgressBar progress=count/>
            <ProgressBar max=0 progress=count/>
            <ProgressBar max=2 progress=count/>
            <ProgressBar progress=count/>
            // <ProgressBar progress=double_count/>

        }
    }

fn main() {
    mount_to_body(App);
}