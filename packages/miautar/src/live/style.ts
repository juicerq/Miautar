import { expressions } from "../core.js"

const states = expressions
  .map(
    (mood) => `
:host([data-mood="${mood}"]) .stance { transform: var(--${mood}); }
:host([data-mood="${mood}"]) .on-${mood} { opacity: 1; }`,
  )
  .join("")

export const style = `
:host {
  --beat: calc(3.6s * var(--pace));
  --start: calc(var(--phase) * -4s);
  position: relative;
  display: block;
  width: 100%;
  aspect-ratio: 1;
  content-visibility: auto;
}
:host([data-mood="thinking"]) { --beat: 1.92s; --start: calc(var(--phase) * -1s); }
:host([data-mood="listening"]) { --beat: 1.7s; --start: calc(var(--phase) * -0.4s); }
div, svg { position: absolute; inset: 0; display: block; width: 100%; height: 100%; }
[class*="on-"] { opacity: 0; transition: opacity 0.16s; }
.body, .glow { transition: opacity 0.35s; }
.stance { transition: transform 0.5s cubic-bezier(0.34, 1.4, 0.64, 1); }
.gaze { transition: transform 0.25s ease-out; }
.lift, .hop { transform-origin: var(--foot); }
.face, .eyes { transform-origin: var(--face); }
.shade { transform-origin: 50% 95%; }
.ticks { transform-origin: var(--ticks); }
.n1 { --turn: 0.16s; }
.n2 { --turn: 0.32s; }
${states}
:host(:is([data-mood="idle"], [data-mood="happy"])) .lift { animation: float var(--beat) var(--start) infinite ease-in-out; }
:host(:is([data-mood="idle"], [data-mood="happy"])) .shade { animation: hover var(--beat) var(--start) infinite ease-in-out; }
:host([data-mood="idle"]) .face { animation: glance calc(9s * var(--pace)) calc(var(--phase) * -9s) infinite ease-in-out; }
:host([data-mood="idle"]) .eyes.on-idle { animation: blink calc(5.2s * var(--pace)) calc(var(--phase) * -5s) infinite; }
:host([data-mood="thinking"]) .lift { animation: labor var(--beat) var(--start) infinite ease-in-out; }
:host([data-mood="thinking"]) .face { animation: watch var(--beat) var(--start) infinite ease-in-out; }
:host([data-mood="thinking"]) .ball { animation: juggle calc(var(--beat) / 2) calc(var(--start) + var(--turn, 0s)) infinite ease-in-out; }
:host([data-mood="listening"]) .lift { animation: call var(--beat) var(--start) infinite; }
:host([data-mood="listening"]) .shade { animation: land var(--beat) var(--start) infinite; }
:host([data-mood="listening"]) .ticks { animation: ring var(--beat) var(--start) infinite; }
:host([data-mood="listening"]) .eyes.on-listening { animation: blink 3.6s calc(var(--phase) * -3s) infinite; }
:host([data-mood="sad"]) .glow { opacity: 0; }
:host([data-gazing]) .face { animation: none; }
:host([data-still]) * { animation-play-state: paused !important; }
@media (prefers-reduced-motion: reduce) { * { animation: none !important; transition: none !important; } }
@keyframes float { 0%, 100% { transform: translateY(1.2%); } 50% { transform: translateY(-3.6%); } }
@keyframes hover { 0%, 100% { transform: none; opacity: 1; } 50% { transform: scale(0.86); opacity: 0.66; } }
@keyframes glance { 0%, 40%, 100% { transform: none; } 45%, 72% { transform: translate(calc(var(--side) * -7%), 1%); } 77%, 94% { transform: translate(calc(var(--side) * 1%), -2%); } }
@keyframes blink { 0%, 95%, 100% { transform: none; } 97.5% { transform: scaleY(0.12); } }
@keyframes labor { 0%, 100% { transform: rotate(-5deg) scale(1.02, 0.98); } 25%, 75% { transform: rotate(0deg) scale(0.985, 1.02); } 50% { transform: rotate(5deg) scale(1.02, 0.98); } }
@keyframes watch { 0%, 100% { transform: translate(-5%, 1%); } 50% { transform: translate(5%, 1%); } }
@keyframes juggle { 0%, 60%, 100% { transform: none; } 30% { transform: translateY(-6%); } }
@keyframes call { 0%, 8%, 66%, 100% { transform: none; } 8% { animation-timing-function: ease-in; } 16% { transform: scale(1.06, 0.9); animation-timing-function: cubic-bezier(0.2, 0.7, 0.4, 1); } 32% { transform: translateY(-9%) scale(0.97, 1.04); animation-timing-function: cubic-bezier(0.6, 0, 0.8, 0.4); } 46% { transform: scale(1.05, 0.92); } 56% { transform: scale(0.985, 1.02); } }
@keyframes land { 0%, 16%, 46%, 100% { transform: none; opacity: 1; } 32% { transform: scale(0.78); opacity: 0.55; } }
@keyframes ring { 0%, 100% { transform: scale(0.86); } 30%, 60% { transform: none; } }
`
