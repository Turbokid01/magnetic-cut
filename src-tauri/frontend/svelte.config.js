/** @type {import('@sveltejs/vite-plugin-svelte').SvelteConfig} */
import sveltePreprocess from 'svelte-preprocess';

const config = {
  preprocess: sveltePreprocess(),
  compilerOptions: {
    runes: true, // Enable Svelte 5 runes
  },
};

export default config;