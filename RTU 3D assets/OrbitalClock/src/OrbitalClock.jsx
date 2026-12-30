import React, { useCallback, useEffect, useRef, useState } from 'react'
import './OrbitalClock.css'
import {
  HOUR_LABELS,
  MINUTE_LABELS,
  ORBITS,
  SECOND_MARKS,
  getClockValues,
  getOrbitalPoint,
} from './clockLogic'

function useDoomsdayTick() {
  const ctxRef = useRef(null)

  useEffect(() => {
    const unlock = () => {
      if (!ctxRef.current) {
        ctxRef.current = new (window.AudioContext || window.webkitAudioContext)()
      } else if (ctxRef.current.state === 'suspended') {
        ctxRef.current.resume()
      }
    }
    window.addEventListener('pointerdown', unlock, { once: true })
    window.addEventListener('keydown', unlock, { once: true })
    return () => {
      window.removeEventListener('pointerdown', unlock)
      window.removeEventListener('keydown', unlock)
    }
  }, [])

  const tick = useCallback(() => {
    const ctx = ctxRef.current
    if (!ctx || ctx.state !== 'running') return

    const now = ctx.currentTime
    const master = ctx.createGain()
    master.gain.setValueAtTime(0.17, now)
    master.connect(ctx.destination)

    {
      const osc = ctx.createOscillator()
      const gain = ctx.createGain()
      osc.type = 'sine'
      osc.frequency.setValueAtTime(68, now)
      osc.frequency.exponentialRampToValueAtTime(38, now + 0.12)
      gain.gain.setValueAtTime(0.001, now)
      gain.gain.linearRampToValueAtTime(0.55, now + 0.001)
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18)
      osc.connect(gain)
      gain.connect(master)
      osc.start(now)
      osc.stop(now + 0.22)
    }

    {
      const osc = ctx.createOscillator()
      const gain = ctx.createGain()
      osc.type = 'sine'
      osc.frequency.setValueAtTime(210, now)
      osc.frequency.exponentialRampToValueAtTime(140, now + 0.06)
      gain.gain.setValueAtTime(0.001, now)
      gain.gain.linearRampToValueAtTime(0.30, now + 0.001)
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.09)
      osc.connect(gain)
      gain.connect(master)
      osc.start(now)
      osc.stop(now + 0.12)
    }

    {
      const sampleRate = ctx.sampleRate
      const frameCount = Math.ceil(sampleRate * 0.004)
      const buf = ctx.createBuffer(1, frameCount, sampleRate)
      const data = buf.getChannelData(0)
      for (let i = 0; i < frameCount; i++) data[i] = Math.random() * 2 - 1

      const src = ctx.createBufferSource()
      src.buffer = buf

      const bp = ctx.createBiquadFilter()
      bp.type = 'bandpass'
      bp.frequency.value = 1100
      bp.Q.value = 14

      const gain = ctx.createGain()
      gain.gain.setValueAtTime(0.001, now)
      gain.gain.linearRampToValueAtTime(0.22, now + 0.0005)
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.035)

      src.connect(bp)
      bp.connect(gain)
      gain.connect(master)
      src.start(now)
      src.stop(now + 0.04)
    }

    {
      const osc = ctx.createOscillator()
      const gain = ctx.createGain()
      osc.type = 'sine'
      osc.frequency.setValueAtTime(32, now)
      gain.gain.setValueAtTime(0.001, now)
      gain.gain.linearRampToValueAtTime(0.18, now + 0.002)
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.22)
      osc.connect(gain)
      gain.connect(master)
      osc.start(now)
      osc.stop(now + 0.25)
    }
  }, [])

  return tick
}

function OrbitalScale({ className, marks, currentValue, period, orbit }) {
  return (
    <div className={`clock-scale ${className}`}>
      {marks.map(({ value, label }) => {
        const { x, y } = getOrbitalPoint({ value, currentValue, period, orbit })
        return (
          label ? (
            <span key={value} className="clock-number" style={{ transform: `translate(-50%, -50%) translate(${x}px, ${y}px)` }}>
              {label}
            </span>
          ) : (
            <span key={value} className="clock-dot" style={{ transform: `translate(-50%, -50%) translate(${x}px, ${y}px)` }} />
          )
        )
      })}
    </div>
  )
}

export default function OrbitalClock() {
  const [time, setTime] = useState(() => new Date())
  const tick = useDoomsdayTick()

  useEffect(() => {
    let frameId
    let timeoutId
    let disposed = false

    const draw = () => {
      setTime(new Date())
      frameId = requestAnimationFrame(draw)
    }

    const scheduleSecond = () => {
      const delay = 1000 - (Date.now() % 1000)
      timeoutId = window.setTimeout(() => {
        if (disposed) return
        tick()
        scheduleSecond()
      }, delay)
    }

    frameId = requestAnimationFrame(draw)
    scheduleSecond()

    return () => {
      disposed = true
      cancelAnimationFrame(frameId)
      clearTimeout(timeoutId)
    }
  }, [tick])

  const values = getClockValues(time)

  return (
    <div className="standalone-shell">
      <div className="orbital-clock" aria-label="Orbital Clock">
        <div className="clock-orbit">
          <div className="clock-comet" />
        </div>

        <OrbitalScale
          className="clock-scale--hour"
          marks={HOUR_LABELS.map(value => ({ value, label: String(value) }))}
          currentValue={values.hour}
          period={12}
          orbit={ORBITS.hour}
        />
        <OrbitalScale
          className="clock-scale--minute"
          marks={MINUTE_LABELS.map(value => ({ value, label: String(value) }))}
          currentValue={values.minute}
          period={60}
          orbit={ORBITS.minute}
        />
        <OrbitalScale
          className="clock-scale--second"
          marks={SECOND_MARKS}
          currentValue={values.second}
          period={60}
          orbit={ORBITS.second}
        />

        <div className="clock-beams" aria-hidden="true">
          <div className="clock-beam clock-beam--hour" />
          <div className="clock-beam clock-beam--minute" />
          <div className="clock-beam clock-beam--second" />
        </div>

        <div className="clock-core-glow" aria-hidden="true">
          <div className="clock-core" />
        </div>
      </div>
    </div>
  )
}
