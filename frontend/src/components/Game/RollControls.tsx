import React from 'react'

interface RollControlsProps {
  onRoll: (pins: number) => void
  maxPins: number
  canRoll: boolean
  loading: boolean
  className?: string
}

export function RollControls({ onRoll, maxPins, canRoll, loading, className = '' }: RollControlsProps) {
  const handleRoll = async (pins: number) => {
    if (canRoll && !loading && pins <= maxPins) {
      await onRoll(pins)
    }
  }

  return (
    <div className={`flex flex-col items-center gap-4 ${className}`}>
      <div className="grid grid-cols-6 gap-2">
        {[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((pins) => {
          const disabled = !canRoll || loading || pins > maxPins
          return (
            <button
              key={pins}
              onClick={() => handleRoll(pins)}
              disabled={disabled}
              className={`
                w-12 h-12 rounded-lg font-bold text-lg transition-all
                ${
                  disabled
                    ? 'bg-gray-300 text-gray-500 cursor-not-allowed'
                    : 'bg-blue-500 text-white hover:bg-blue-600 active:bg-blue-700'
                }
              `}
            >
              {pins}
            </button>
          )
        })}
      </div>
      {!canRoll && (
        <p className="text-gray-600">Frame complete - Game in progress</p>
      )}
    </div>
  )
}
