// Menus déroulants : ouverture au survol sur desktop, bascule au tap sur mobile.
// Le clic reste le comportement natif du <summary> pour le clavier et le tactile.

const HOVER_MENU = "details[data-hover-menu]";
const POPOVER = "details[data-popover]";

let lastPointerType = null;

function targetOf(event) {
  return event.target instanceof Element ? event.target : null;
}

function canHover() {
  return window.matchMedia("(hover: hover)").matches;
}

// Un tap tactile déclenche aussi pointerover : on ne veut ouvrir au survol que
// pour une vraie souris, sinon le clic natif refermerait le menu juste après.
document.addEventListener(
  "pointerdown",
  (event) => {
    lastPointerType = event.pointerType || null;
  },
  true,
);

document.addEventListener("pointerover", (event) => {
  if (event.pointerType !== "mouse") return;
  const target = targetOf(event);
  const menu = target?.closest(HOVER_MENU);
  if (!menu || menu.contains(event.relatedTarget)) return;
  menu.open = true;
});

document.addEventListener("pointerout", (event) => {
  if (event.pointerType !== "mouse") return;
  const target = targetOf(event);
  const menu = target?.closest(HOVER_MENU);
  if (!menu || menu.contains(event.relatedTarget)) return;
  menu.open = false;
});

document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape") return;
  document
    .querySelectorAll(`${HOVER_MENU}[open], ${POPOVER}[open]`)
    .forEach((menu) => {
      menu.open = false;
      menu.querySelector("summary")?.focus();
    });
});

document.addEventListener("click", (event) => {
  const target = targetOf(event);
  if (!target) return;

  const summary = target.closest("summary");
  if (summary?.parentElement?.matches(HOVER_MENU)) {
    // Souris sur un appareil survolable : le menu est déjà ouvert, le clic ne
    // doit pas le refermer. Entrée (detail = 0) et tactile restent natifs.
    if (
      event.detail > 0 &&
      lastPointerType === "mouse" &&
      canHover()
    ) {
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
  // Les popovers de filtres s'ouvrent au clic et restent ouverts tant que
  // l'utilisateur interagit avec eux ; seul un clic extérieur les referme.
  document.querySelectorAll(`${POPOVER}[open]`).forEach((popover) => {
    if (!popover.contains(target)) popover.open = false;
  });
});
