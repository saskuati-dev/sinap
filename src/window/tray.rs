//! Ícone na bandeja do sistema.

use crate::core::app::{Event, Order};
use crate::core::lang::t;
use tokio::sync::{mpsc, watch};

/// O que muda o ícone: ligado ou não, e o idioma do menu.
pub type Wish = (bool, String);

struct Icon(mpsc::Sender<Event>);

impl Icon {
    fn send(&self, o: Order) {
        let _ = self.0.try_send(Event::Order(o));
    }
}

impl ksni::Tray for Icon {
    fn id(&self) -> String {
        "verso".into()
    }

    fn title(&self) -> String {
        "Verso".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let Ok(img) = image::load_from_memory(include_bytes!("../../packaging/verso-48.png")) else { return vec![] };
        let (width, height) = (img.width() as i32, img.height() as i32);
        let mut data = img.into_rgba8().into_vec();
        for p in data.chunks_exact_mut(4) {
            p.rotate_right(1); // RGBA para ARGB
        }
        vec![ksni::Icon { width, height, data }]
    }

    fn activate(&mut self, _: i32, _: i32, _: Option<String>) {
        self.send(Order::ShowHide);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let mut all = vec![];
        for (o, label) in Order::ALL {
            if o == Order::Quit {
                all.push(ksni::MenuItem::Separator);
            }
            let item = ksni::menu::StandardItem {
                label: t(label).into(),
                activate: Box::new(move |i: &mut Self, _| i.send(o)),
                ..Default::default()
            };
            all.push(item.into());
        }
        all
    }
}

/// Mantém o ícone conforme os ajustes, enquanto o programa viver.
pub async fn keep(tx: mpsc::Sender<Event>, mut wish: watch::Receiver<Wish>) {
    use ksni::TrayMethods;
    let mut icon: Option<ksni::Handle<Icon>> = None;
    loop {
        let on = wish.borrow_and_update().0;
        match (&icon, on) {
            (None, true) => {
                // Sem bandeja agora, espera uma aparecer.
                icon = Icon(tx.clone()).assume_sni_available(true).disable_dbus_name(true).spawn().await.ok();
            }
            (Some(i), true) => drop(i.update(|_| ()).await),
            (Some(i), false) => {
                i.shutdown().await;
                icon = None;
            }
            (None, false) => {}
        }
        if wish.changed().await.is_err() {
            return;
        }
    }
}
