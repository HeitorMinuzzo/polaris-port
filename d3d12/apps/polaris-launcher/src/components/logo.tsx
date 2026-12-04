import { useId } from "react"

/** The launcher's mark: a four-pointed star on a night-blue tile. */
export function Logo({ className }: { className?: string }) {
  const id = useId()
  return (
    <svg viewBox="0 0 64 64" className={className} aria-hidden="true">
      <defs>
        <linearGradient id={`${id}-tile`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#262b45" />
          <stop offset="1" stopColor="#14162a" />
        </linearGradient>
        <linearGradient id={`${id}-star`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#c3ceff" />
          <stop offset="1" stopColor="#6f78f5" />
        </linearGradient>
        <radialGradient id={`${id}-glow`}>
          <stop offset="0" stopColor="#8b98ff" stopOpacity="0.45" />
          <stop offset="1" stopColor="#8b98ff" stopOpacity="0" />
        </radialGradient>
      </defs>
      <rect width="64" height="64" rx="15" fill={`url(#${id}-tile)`} />
      <rect x="0.5" y="0.5" width="63" height="63" rx="14.5" fill="none" stroke="#ffffff" strokeOpacity="0.08" />
      <circle cx="32" cy="32" r="20" fill={`url(#${id}-glow)`} />
      <path d="M32 9 L36.5 27.5 L55 32 L36.5 36.5 L32 55 L27.5 36.5 L9 32 L27.5 27.5 Z" fill={`url(#${id}-star)`} />
    </svg>
  )
}
