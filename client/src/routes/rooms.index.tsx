import { createFileRoute, Link, useRouter } from '@tanstack/react-router'
import React from 'react'

export const Route = createFileRoute('/rooms/')({
  component: RouteComponent,
})

type RoomItem = {
  id: string
  name: string
  invite_code: string
  has_password: boolean
  is_owner: boolean
}

function RouteComponent() {
  const [rooms, setRooms] = React.useState<RoomItem[]>([])
  const [loading, setLoading] = React.useState(true)
  const [error, setError] = React.useState('')

  const router = useRouter()

  React.useEffect(() => {
    const load = async () => {
      try {
        const API_URL = import.meta.env.VITE_API_URL
        const protocol = window.location.protocol === 'https' ? 'https' : 'http'
        const res = await fetch(`${protocol}://${API_URL}/api/rooms/my`, {
          credentials: 'include',
        })
        if (res.status === 401) {
          setError('Failed to load rooms')
          return
        }
        if (!res.ok) {
          setError('failed to load rooms')
          return
        }
        const data = await res.json()
        setRooms(data)
      } catch {
        setError('Cannot connect to server')
      } finally {
        setLoading(false)
      }
    }
    load()
  }, [router])
  return (
    <div className="min-h-screen bg-slate-900 p-6">
      <div className="max-w-2xl mx-auto space-y-6">
        <div className="flex items-center justify-between">
          <h1 className="text-2xl font-bold text-white">My Rooms</h1>
          <div className="flex gap-2">
            <Link
              to="/rooms/create"
              className="px-4 py-2 bg-emerald-500 text-slate-900 font-semibold rounded-xl text-sm"
            >
              Create
            </Link>
            <Link
              to="/rooms/join"
              className="px-4 py-2 bg-slate-700 text-white font-semibold rounded-xl text-sm"
            >
              Join
            </Link>
          </div>
        </div>

        {loading && <p className="text-slate-400">Loading...</p>}
        {error && <p className="text-red-400">{error}</p>}

        {!loading && rooms.length === 0 && (
          <div className="text-slate-400 bg-slate-800/60 border border-slate-700 rounded-2xl p-6 text-center">
            You have no rooms yet.
          </div>
        )}

        <div className="space-y-3">
          {rooms.map((room) => (
            <button
              key={room.id}
              onClick={() =>
                router.navigate({
                  to: '/chat/$roomId',
                  params: { roomId: room.id },
                })
              }
              className="w-full text-left p-4 rounded-2xl bg-slate-800/80 border border-slate-700 hover:border-emerald-500/40 transition"
            >
              <div className="flex items-center justify-between gap-3">
                <div>
                  <div className="text-white font-semibold">{room.name}</div>
                  <div className="text-xs text-slate-400 mt-1">
                    Code:{' '}
                    <span className="font-mono text-emerald-400">
                      {room.invite_code}
                    </span>
                    {room.has_password
                      ? ' · Password protected'
                      : ' · No password'}
                  </div>
                </div>
                {room.is_owner && (
                  <span className="text-xs px-2 py-1 rounded-full bg-emerald-500/15 text-emerald-400">
                    Owner
                  </span>
                )}
              </div>
            </button>
          ))}
        </div>

        <Link
          to="/"
          className="inline-block text-sm text-slate-400 hover:text-white"
        >
          ← Back to Home
        </Link>
      </div>
    </div>
  )
}
