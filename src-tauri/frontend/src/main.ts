import './app.css';
import App from './App.svelte';
import { initStores } from '$lib/stores';

initStores();

const app = new App({
  target: document.getElementById('app')!,
});

export default app;