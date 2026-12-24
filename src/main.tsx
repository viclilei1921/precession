import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './app';
import { setupLog } from './bridge/log';
import { setupSysPlatform } from './bridge/sys';
import { setupI18n } from './i18n';
import { setupSettings } from './settings';
import './style/index.css';

async function main() {
  await setupLog();
  await setupSysPlatform();
  await setupSettings();
  await setupI18n();

  ReactDOM.createRoot(document.body).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>
  );
}

void main();
