import { createFileRoute, Link } from '@tanstack/react-router'
import { toast } from 'react-hot-toast'

export const Route = createFileRoute('/')({ component: Home })

function Home() {
  return (
    <div className="min-h-screen bg-linear-to-br from-slate-900 via-slate-800 to-slate-900 flex items-center justify-center p-6">
      <div className="max-w-md w-full text-center space-y-8">
        <div className="space-y-3">
          <h1 className="text-4xl font-bold tracking-tight text-white">
            Real-time Chat
          </h1>
          <p className="text-slate-400 text-lg">
            Built with <span className="text-emerald-400">Rust</span> (Tokio +
            Axum) + <span className="text-sky-400">React</span> (TanStack
            Router)
          </p>
        </div>

        <div className="flex flex-col sm:flex-row gap-3 justify-center">
          <Link
            to="/rooms"
            className="px-6 py-3 bg-emerald-500 text-slate-900 font-semibold rounded-xl text-center"
          >
            My Room
          </Link>
          <Link
            to="/rooms/create"
            className="px-6 py-3 bg-emerald-500 text-slate-900 font-semibold rounded-xl text-center"
          >
            Create Room
          </Link>
          <Link
            to="/rooms/join"
            className="px-6 py-3 bg-slate-700 text-white font-semibold rounded-xl text-center"
          >
            Join Room
          </Link>
          <Link
            to="/login"
            className="px-6 py-3 bg-slate-800 text-slate-300 font-semibold rounded-xl text-center"
          >
            Login
          </Link>
        </div>
      </div>
    </div>
  )
}
