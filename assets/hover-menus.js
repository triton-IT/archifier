// Menus déroulants : ouverture au survol, fermeture à la sortie du pointeur.
// Le clic reste disponible pour le clavier et les écrans tactiles, mais ne
// referme pas un menu déjà ouvert par le survol sur un pointeur classique.

const HOVER_MENU = "details[data-hover-menu]";

function targetOf(event) {
  return event.target instanceof Element ? event.target : null;
}

document.addEventListener("pointerover", (event) => {
  const target = targetOf(event);
  const menu = target?.closest(HOVER_MENU);
  if (!menu || menu.contains(event.relatedTarget)) return;
  menu.open = true;
});

document.addEventListener("pointerout", (event) => {
  const target = targetOf(event);
  const menu = target?.closest(HOVER_MENU);
  if (!menu || menu.contains(event.relatedTarget)) return;
  menu.open = false;
});

document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape") return;
  document.querySelectorAll(`${HOVER_MENU}[open]`).forEach((menu) => {
    menu.open = false;
    menu.querySelector("summary")?.focus();
  });
});

document.addEventListener("click", (event) => {
  const target = targetOf(event);
  if (!target) return;

  const summary = target.closest("summary");
  if (summary?.parentElement?.matches(HOVER_MENU)) {
    // Entrée (detail = 0) conserve le comportement natif du <summary>.
    if (event.detail > 0 && window.matchMedia("(hover: hover)").matches) {
      event.preventDefault();
    }
    return;
  }

  const closer = target.closest("[data-menu-close]");
  if (closer) {
    const menu = closer.closest(HOVER_MENU);
    if (menu) {
      menu.open = false;
      return;
    }
  }

  document.querySelectorAll(`${HOVER_MENU}[open]`).forEach((menu) => {
    if (!menu.contains(target)) menu.open = false;
  });
});
