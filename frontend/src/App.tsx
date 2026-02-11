import { BrowserRouter as Router, Routes, Route, Link } from 'react-router-dom'
import { GameProvider } from '@/contexts/GameContext'
import { GameBoard } from '@/components/Game/GameBoard'
import { Dashboard } from '@/components/Analytics/Dashboard'
import './index.css'

function App() {
  return (
    <Router>
      <div className="min-h-screen bg-gray-100">
        <nav className="bg-white shadow-md">
          <div className="max-w-6xl mx-auto px-6 py-4">
            <div className="flex items-center justify-between">
              <h1 className="text-2xl font-bold text-gray-800">Bowling Game</h1>
              <div className="flex gap-4">
                <Link
                  to="/"
                  className="px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600"
                >
                  Play
                </Link>
                <Link
                  to="/analytics"
                  className="px-4 py-2 bg-green-500 text-white rounded-lg hover:bg-green-600"
                >
                  Analytics
                </Link>
              </div>
            </div>
          </div>
        </nav>

        <main className="py-8">
          <Routes>
            <Route
              path="/"
              element={
                <GameProvider>
                  <GameBoard />
                </GameProvider>
              }
            />
            <Route path="/analytics" element={<Dashboard />} />
          </Routes>
        </main>
      </div>
    </Router>
  )
}

export default App
