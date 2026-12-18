import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import { setupI18n } from './i18n';
import { setupSettings } from './settings';
import './style/index.css';

async function bootstrap() {
  await setupSettings();
  await setupI18n();

  ReactDOM.createRoot(document.body).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>
  );
}

void bootstrap();
