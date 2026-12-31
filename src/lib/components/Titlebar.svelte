<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";

  const appWindow = getCurrentWindow();

  async function minimize() {
    await appWindow.minimize();
  }

  async function toggleMaximize() {
    await appWindow.toggleMaximize();
  }

  async function close() {
    await appWindow.close();
  }
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="titlebar-brand" data-tauri-drag-region>
    <span class="brand-name">PLAYLE</span>
    <span class="brand-by">by NonameHIQ</span>
  </div>

  <div class="window-controls">
    <button onclick={minimize} aria-label="Minimize">
      <span class="minimize-icon"></span>
    </button>

    <button onclick={toggleMaximize} aria-label="Maximize">
      <span class="maximize-icon"></span>
    </button>

    <button class="close-button" onclick={close} aria-label="Close">
      <span>×</span>
    </button>
  </div>
</header>

<style>
  .titlebar {
    height: 38px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    user-select: none;
    app-region: drag;
    flex-shrink: 0;
  }

  .titlebar-brand {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-left: 16px;
  }

  .brand-name {
    font-size: 12px;
    font-weight: 800;
    letter-spacing: 1.5px;
  }

  .brand-by {
    font-size: 10px;
    opacity: 0.45;
  }

  .window-controls {
    display: flex;
    height: 100%;
    app-region: no-drag;
  }

  .window-controls button {
    width: 46px;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  .window-controls button:hover {
    background: rgba(255, 255, 255, 0.09);
  }

  .window-controls .close-button:hover {
    background: #e81123;
    color: white;
  }

  .minimize-icon {
    width: 10px;
    height: 1px;
    background: currentColor;
  }

  .maximize-icon {
    width: 9px;
    height: 9px;
    border: 1px solid currentColor;
  }

  .close-button span {
    font-size: 22px;
    line-height: 1;
    font-weight: 300;
  }
</style>