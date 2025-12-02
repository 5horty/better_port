use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;


fn main() {
    leptos::mount::mount_to_body(|| view! {<App />});
}

#[component]
fn test()-> impl IntoView{
    view!{
        "hello world"
    }
}
#[component]
fn app()-> impl IntoView{
    view!{
        <Router>
            <Routes fallback = || "tesg world"> 
            <Route path = path!("/") view = Landing />
            <Route path = path!("/landing") view = main_page />
            <Route path = path!("/grades") view = Grades />
            </Routes >
        </Router>
        //<Test />
    }
}

#[component]
pub fn Foreground() -> impl IntoView {
    let navigate = leptos_router::hooks::use_navigate();
    view! {
            <video
             autoplay
             muted
             playsinline
             id="fg-video"
             on:ended=move|_|{navigate("/landing", Default::default())}
             >
                <source src="videos/gyro_good.webm" type="video/webm" />
            </video>
    }
}

#[component]
pub fn sides() -> impl IntoView {
    view! {
        <div id = "left">
            <img
            id = "loading"
            src = "videos/images/loading-11-29-2025.png"/>
        </div>
        <div id = "right">
            <img
            id = "portfolio"
            src = "videos/images/portfolio-11-29-2025.png"/>

        </div>
    }
}
#[component]
fn landing() -> impl IntoView{
    view! {
        <Foreground />
        <Sides />
    }
}

#[component]
fn Background() -> impl IntoView {
    view! {
            <video
                autoplay
                muted
                loop
                playsinline
                id="bg-video">

                <source src="videos/gyro_good.webm" type="video/webm" />
            </video>

    }
}
#[component]
fn body() -> impl IntoView {
    view! {
        <div
        id = "body">
            <img
            id = "pfp"
            src = "videos/images/pfp.png"/>
            <h1>
                "hello world"
            </h1>
            <Nav />
            <Content  />


        </div>
    }
}
#[component]
fn nav() -> impl IntoView {
    view! {
        <nav id = "nav">
                <a href = "/grades">
            <button id = "button_to_grades">
            "go to grades"
            </button>
            </a>
        </nav>
    }
}

#[component]
fn Content() -> impl IntoView {
    view! {
        <div id = "content">
            <h1>
                "GRADES"
            </h1>

        </div>

    }
}
fn main_page()-> impl IntoView{
    view!{
        <Body />
        <Background />
    }
}

#[component]
fn grades() -> impl IntoView {
    view! {
        <div id = "page_grades">
            <div id = "page_grades_inner">
                <h1>
                    "hello world"
                </h1>
                <table border = "1" id = "table_contents">
                    <thead>
                        <tr><th>"Module"</th><th>"Grade/Mark"</th></tr>
                    </thead>
                    <tbody>
                        
                    </tbody>
                </table>
            </div>
            <div class = "bubbles">
                <span></span>
                <span></span>
                <span></span>
                <span></span>
                <span></span>
                <span></span>
                <span></span>
                <span></span>
                <span></span>
            </div>
        </div>
    }
}








