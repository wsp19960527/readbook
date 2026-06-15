const FOLIATE_BASE = `${import.meta.env.BASE_URL}foliate-js/`;

export async function loadFoliateView(): Promise<void> {
  await import(/* @vite-ignore */ `${FOLIATE_BASE}view.js`);
}

export async function loadFoliateOverlayer(): Promise<{
  Overlayer: {
    highlight: unknown;
    underline: unknown;
    strikethrough: unknown;
    squiggly: unknown;
  };
}> {
  return import(/* @vite-ignore */ `${FOLIATE_BASE}overlayer.js`);
}
