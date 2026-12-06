// Dioxus router configuration
//
// Routes wired to pure UI screens (no business logic)
// All screens are wrapped in LazyScreen for deferred rendering.

use crate::ui::components::lazy_screen::LazyScreen;
use crate::ui::screens::{
    AboutAgencyScreen, AdminScreen, AgencyHomeScreen, CalendarScreen, EventDetailScreen,
    EventsScreen, GameScreen, GardenScreen, MyBookingsScreen, OrderDetailScreen, OrdersScreen,
    ProfileQuestsScreen, ProfileScreen as GivelProfileScreen, QuestsScreen, ReferralsScreen,
    SecretEventsScreen, SkateScreen, SuccessScreen, TechTreeScreen,
};
use dioxus::prelude::*;

/// Routes component that renders router
#[component]
pub fn Routes() -> Element {
    rsx! {
        Router::<Route> {}
    }
}

/// Application route enum (must be public for use in other modules)
#[derive(Clone, Routable, PartialEq, Debug)]
pub enum Route {
    #[route("/")]
    Home {},
    #[route("/catalog")]
    Catalog {},
    #[route("/services")]
    Services {},
    #[route("/transport")]
    Transport {},
    #[route("/application")]
    Application {},
    #[route("/menu")]
    Menu {},
    #[route("/sets")]
    Sets {},
    #[route("/sommelier")]
    Sommelier {},
    #[route("/accessories")]
    Accessories {},
    #[route("/tea")]
    Tea {},
    #[route("/events")]
    Events {},
    #[route("/events/:id")]
    EventDetail { id: String },
    #[route("/my-bookings")]
    MyBookings {},
    #[route("/quests")]
    Quests {},
    #[route("/calendar")]
    Calendar {},
    #[route("/secret-events")]
    SecretEvents {},
    #[route("/about-agency")]
    AboutAgency {},
    #[route("/cart")]
    Cart {},
    #[route("/checkout")]
    Checkout {},
    #[route("/success/:id")]
    Success { id: String },
    #[route("/orders")]
    Orders {},
    #[route("/orders/:id")]
    OrderDetail { id: String },
    #[route("/profile")]
    Profile {},
    #[route("/agency/quests")]
    ProfileQuests {},
    #[route("/agency/quests/:id")]
    ProfileQuestEntry { id: String },
    #[route("/garden")]
    Garden {},
    #[route("/game")]
    Game {},
    #[route("/skate")]
    Skate {},
    #[route("/referrals")]
    Referrals {},
    #[route("/tech-tree")]
    TechTree {},
    #[route("/admin")]
    Admin {},
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}

// Route handlers using screen components — each wrapped in LazyScreen
// so the browser paints a skeleton before the heavy screen mounts.

#[component]
fn Catalog() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Home() -> Element {
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Services() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Transport() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Application() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Profile() -> Element {
    rsx! {
        GivelProfileScreen {}
    }
}

#[component]
fn Menu() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Sets() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Sommelier() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Accessories() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Tea() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Events() -> Element {
    rsx! {
        LazyScreen {
            EventsScreen {}
        }
    }
}

#[component]
fn EventDetail(id: String) -> Element {
    rsx! {
        LazyScreen {
            EventDetailScreen { id }
        }
    }
}

#[component]
fn MyBookings() -> Element {
    rsx! {
        LazyScreen {
            MyBookingsScreen {}
        }
    }
}

#[component]
fn Quests() -> Element {
    rsx! {
        LazyScreen {
            QuestsScreen {}
        }
    }
}

#[component]
fn Calendar() -> Element {
    rsx! {
        LazyScreen {
            CalendarScreen {}
        }
    }
}

#[component]
fn SecretEvents() -> Element {
    rsx! {
        LazyScreen {
            SecretEventsScreen {}
        }
    }
}

#[component]
fn AboutAgency() -> Element {
    rsx! {
        LazyScreen {
            AboutAgencyScreen {}
        }
    }
}

#[component]
fn Cart() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Checkout() -> Element {
    // Good Time Agency: legacy product route is closed for users.
    // Screen module stays compiled; the route lands on the agency home.
    rsx! {
        LazyScreen {
            AgencyHomeScreen {}
        }
    }
}

#[component]
fn Success(id: String) -> Element {
    rsx! {
        LazyScreen {
            SuccessScreen { id }
        }
    }
}

#[component]
fn Orders() -> Element {
    rsx! {
        LazyScreen {
            OrdersScreen {}
        }
    }
}

#[component]
fn OrderDetail(id: String) -> Element {
    rsx! {
        LazyScreen {
            OrderDetailScreen { id }
        }
    }
}

#[component]
fn ProfileQuests() -> Element {
    rsx! {
        LazyScreen {
            ProfileQuestsScreen { preselect: None }
        }
    }
}

/// Direct quest landing: `/quests/5` from a bot deep-link button, the home
// badge, or an invite. The screen preselects that quest's dialog.
#[component]
fn ProfileQuestEntry(id: String) -> Element {
    rsx! {
        LazyScreen {
            ProfileQuestsScreen { preselect: id.parse::<i64>().ok() }
        }
    }
}

#[component]
fn Garden() -> Element {
    rsx! {
        LazyScreen { heavy: true,
            GardenScreen {}
        }
    }
}

#[component]
fn Skate() -> Element {
    // Not wrapped in LazyScreen: the screen already defers its own weight by
    // importing three.js at runtime, and a second loading shell just delays
    // the canvas the player is waiting for.
    rsx! {
        SkateScreen {}
    }
}

#[component]
fn Game() -> Element {
    rsx! {
        LazyScreen { heavy: true,
            GameScreen {}
        }
    }
}

#[component]
fn Referrals() -> Element {
    rsx! {
        LazyScreen {
            ReferralsScreen {}
        }
    }
}

#[component]
fn TechTree() -> Element {
    rsx! {
        LazyScreen { heavy: true,
            TechTreeScreen {}
        }
    }
}

#[component]
fn Admin() -> Element {
    rsx! {
        AdminScreen {}
    }
}

#[component]
fn NotFound(route: Vec<String>) -> Element {
    let path = route
        .iter()
        .map(|s| s.as_str())
        .collect::<Vec<&str>>()
        .join("/");
    rsx! {
        div { style: "
            min-height: 100vh;
            background: #ffffff;
            color: #0f172a;
            font-family: 'Press Start 2P', monospace;
            display: flex; flex-direction: column;
            align-items: center; justify-content: center;
            text-align: center; padding: 24px;
        ",
            div { style: "font-size: 48px; margin-bottom: 16px;", "🔍" }
            h1 { style: "font-size: 18px; color: #ff4757; margin-bottom: 8px;", "404" }
            p { style: "font-size: 12px; color: #8b8b9e;", "Page not found: {path}" }
        }
    }
}
