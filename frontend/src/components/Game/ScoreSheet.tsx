import React from 'react'
import type { Frame } from '@/types'

interface ScoreSheetProps {
  frames: (Frame | null)[]
  currentFrame: number
  className?: string
}

export function ScoreSheet({ frames, currentFrame, className = '' }: ScoreSheetProps) {
  const getFrameRolls = (frame: Frame | null) => {
    if (!frame) return ['', '']
    if (frame.is_strike) return ['X', '']
    if (frame.is_spare) return [frame.rolls[0]?.toString() ?? '', '/']
    return [frame.rolls[0]?.toString() ?? '', frame.rolls[1]?.toString() ?? '']
  }

  return (
    <div className={`overflow-x-auto ${className}`}>
      <table className="min-w-full border-collapse">
        <thead>
          <tr>
            {[1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((num) => (
              <th
                key={num}
                className={`
                  border-2 border-gray-800 px-2 py-2 text-center font-bold
                  ${currentFrame === num - 1 ? 'bg-yellow-200' : ''}
                `}
              >
                {num}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {/* Rolls row */}
          <tr>
            {frames.map((frame, idx) => {
              const rolls = getFrameRolls(frame)
              const isTenth = idx === 9
              return (
                <td
                  key={idx}
                  className={`
                    border-2 border-gray-800 px-1 py-1 text-center
                    ${currentFrame === idx ? 'bg-yellow-200' : ''}
                  `}
                >
                  <div className="flex justify-around text-sm font-mono">
                    {isTenth ? (
                      <>
                        <span>{rolls[0]}</span>
                        <span>{rolls[1]}</span>
                        <span>{frame?.rolls[2] === 10 ? 'X' : frame?.rolls[2]?.toString() ?? ''}</span>
                      </>
                    ) : (
                      <>
                        <span>{rolls[0]}</span>
                        <span>{rolls[1]}</span>
                      </>
                    )}
                  </div>
                </td>
              )
            })}
          </tr>
          {/* Score row */}
          <tr>
            {frames.map((frame, idx) => (
              <td
                key={idx}
                className={`
                  border-2 border-gray-800 px-2 py-2 text-center text-lg font-bold
                  ${currentFrame === idx ? 'bg-yellow-200' : ''}
                `}
              >
                {frame?.score ?? ''}
              </td>
            ))}
          </tr>
        </tbody>
      </table>
    </div>
  )
}
