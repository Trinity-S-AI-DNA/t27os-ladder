// About agency screen — Good Time Agency info and contacts.

use crate::ui::components::bottom_nav::BottomNav;
use dioxus::prelude::*;

#[component]
pub fn AboutAgencyScreen() -> Element {
    rsx! {
        div { style: "padding:16px 16px 96px 16px; max-width: 640px; margin: 0 auto;",
            img {
                src: "{crate::ui::assets::logo::MAIN}",
                alt: "Good Time Agency",
                style: "display:block;height:110px;width:auto;max-width:80%;margin:4px auto 12px auto;",
            }
            h1 { style: "font-size:22px; font-weight:700; color:#1f2937; margin:0 0 6px 0; text-align:center;",
                "🌿 Об агентстве"
            }
            p { style: "font-size:14px; color:#334155; margin:0 0 16px 0; line-height:1.6;",
                "Good Time Agency — доступ к приключениям, интересным людям и необычным мероприятиям на острове Панган. Woody Weedpecker становится одной из площадок агентства, а весь бот строится вокруг отдыха, событий и комьюнити."
            }

            div { style: "background:#fff; border:1px solid #e2e8f0; border-radius:12px; padding:16px; margin-bottom:14px;",
                h3 { style: "font-size:15px; font-weight:600; color:#1f2937; margin:0 0 10px 0;",
                    "🧭 Что мы делаем"
                }
                ul { style: "font-size:13px; color:#475569; margin:0; padding-left:18px; line-height:1.8;",
                    li { "Квесты по острову — квадры, три секретных пляжа и охоты за сокровищами с задачами и подсказками" }
                    li { "Календарь мероприятий — события в Woody Weedpecker и на других площадках острова" }
                    li { "Секретные мероприятия — закрытые события на виллах с ограниченным доступом и особыми предложениями для участников бота" }
                }
            }

            div { style: "background:#fff; border:1px solid #e2e8f0; border-radius:12px; padding:16px; margin-bottom:14px;",
                h3 { style: "font-size:15px; font-weight:600; color:#1f2937; margin:0 0 10px 0;",
                    "📞 Связаться с нами"
                }
                p { style: "font-size:13px; color:#475569; margin:0 0 6px 0;",
                    "Быстрее всего — написать нам в Telegram. Организатор отвечает лично и подтверждает заявки на секретные мероприятия."
                }
                p { style: "font-size:13px; color:#475569; margin:0 0 8px 0;",
                    a {
                        href: "https://t.me/goodtimeagency_support",
                        target: "_blank",
                        style: "color:#1d4ed8; text-decoration:none; font-weight:600;",
                        "💬 Telegram: @goodtimeagency_support"
                    }
                }
            }

            p { style: "font-size:11px; color:#94a3b8; text-align:center;",
                "Good Time Agency · Koh Phangan, Thailand"
            }
        }
        BottomNav { cart_count: 0 }
    }
}
