import React from 'react'

interface PinDisplayProps {
  pinsStanding: number
  className?: string
}

export function PinDisplay({ pinsStanding, className = '' }: PinDisplayProps) {
  // Pin positions in a triangle (4-3-2-1 arrangement)
  const pinPositions: Array<{ row: number; col: number; number: number }> = [
    { row: 0, col: 2, number: 7 }, // Back row
    { row: 0, col: 1, number: 8 },
    { row: 0, col: 0, number: 9 },
    { row: 0, col: 3, number: 10 },
    { row: 1, col: 1, number: 4 },
    { row: 1, col: 0, number: 5 },
    { row: 1, col: 2, number: 6 },
    { row: 2, col: 0, number: 2 },
    { row: 2, col: 1, number: 3 },
    { row: 3, col: 0, number: 1 }, // Front pin
  ]

  return (
    <div className={`flex flex-col items-center ${className}`}>
      <div className="relative w-64 h-40 bg-amber-100 rounded-lg p-4">
        {pinPositions.map((pin) => {
          const isStanding = pin.number <= pinsStanding
          return (
            <div
              key={pin.number}
              className={`
                absolute w-8 h-8 rounded-full flex items-center justify-center text-sm font-bold
                ${isStanding ? 'bg-white border-2 border-gray-800 text-gray-800' : 'bg-gray-400 border-2 border-gray-600 text-gray-600 opacity-50'}
              `}
              style={{
                left: `${pin.col * 60 + 20}px`,
                top: `${pin.row * 30 + 10}px`,
              }}
            >
              {pin.number}
            </div>
          )
        })}
      </div>
      <p className="mt-2 text-lg font-semibold text-gray-700">
        Pins Standing: {pinsStanding}
      </p>
    </div>
  )
}
