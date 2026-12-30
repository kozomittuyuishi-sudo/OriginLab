import React from 'react'
import { createRoot } from 'react-dom/client'
import OrbitalClock from './OrbitalClock.jsx'
import './OrbitalClock.css'

const root = createRoot(document.getElementById('root'))
root.render(
  <React.StrictMode>
    <OrbitalClock />
  </React.StrictMode>
)
