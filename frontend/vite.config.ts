import tailwindcss from "@tailwindcss/vite";
import { sveltekit } from "@sveltejs/kit/vite";
import { SvelteKitPWA } from "@vite-pwa/sveltekit";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [
    tailwindcss(),
    sveltekit(),
    SvelteKitPWA({
      registerType: "autoUpdate",
      devOptions: {
        enabled: true,
      },
      manifest: {
        // TODO: (18.04) Adjust the manifest data
        name: "VIS-Ledger",
        short_name: "VIS-Ledger",
        description: "My awesome SvelteKit PWA",
        theme_color: "#4CAF50",
        background_color: "#4CAF50",
        display: "standalone",
        scope: "/",
        start_url: "/",
        icons: [
          { src: "icon-192x192.png", sizes: "192x192", type: "image/png" },
          { src: "icon-512x512.png", sizes: "512x512", type: "image/png" },
          {
            src: "icon-512x512.png",
            sizes: "512x512",
            type: "image/png",
            purpose: "maskable",
          },
        ],
      },
    }),
  ],
  server: {
    proxy: {
      // TODO: (19.04) AFAIK this is not build in production (where the docker setup should be used)
      // Redirects 'localhost:5173/api' to 'localhost:3000/api'
      "/api": {
        target: "http://localhost:3000",
        changeOrigin: true,
        secure: false,
      },
    },
  },
});
