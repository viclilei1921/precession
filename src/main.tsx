import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import './style/index.css';

async function bootstrap() {
  ReactDOM.createRoot(document.body).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>
  );
}

void bootstrap();
