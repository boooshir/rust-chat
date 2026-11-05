import { createFileRoute, Link, useRouter } from '@tanstack/react-router'
import React from 'react'

export const Route = createFileRoute('/rooms/join')({
  component: RouteComponent,
})

function RouteComponent() {
  const [inviteCode, setInviteCode] = React.useState('')
  const [password, setPassword] = React.useState('')
  const [error, setError] = React.useState('')
  const [loading, setLoading] = React.useState(false)

  const router = useRouter()

  const handleJoin = async (e: React.SubmitEvent) => {
    e.preventDefault()
    setError('')
    setLoading(false)

    try {
      const API_URL = import.meta.env.VITE_API_URL
      const protocol = window.location.protocol === 'https' ? 'https' : 'http'
      const res = await fetch(`${protocol}://${API_URL}/api/rooms/join`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        credentials: 'include',
        body: JSON.stringify({
          invite_code: inviteCode.trim(),
          password: password.trim() ? password.trim() : null,
        }),
      })
      if (res.status === 401) {
        setError('Wrong password or unauthorized')
        return
      }
      if (res.status === 404) {
        setError('Room not found')
        return
      }
      if (!res.ok) {
        setError('Failed to join room')
        return
      }
      const data = await res.json()

      router.navigate({ to: '/chat/$roomId', params: { roomId: data.id } })
    } catch {
      setError('Cannot connect to the server')
    } finally {
      setLoading(false)
    }
  }
  return (
    <div className="min-h-screen bg-slate-900 flex items-center justify-center p-6">
      <form
        onSubmit={handleJoin}
        className="w-full max-w-sm space-y-5 bg-slate-800/80 border border-slate-700 rounded-2xl p-8"
      >
        <h1 className="text-2xl font-bold text-white text-center">Join Room</h1>

        {error && (
          <div className="text-sm text-red-400 bg-red-500/10 border border-red-500/20 p-3 rounded-xl">
            {error}
          </div>
        )}

        <input
          value={inviteCode}
          onChange={(e) => setInviteCode(e.target.value)}
          placeholder="6-digit invite code"
          className="w-full px-4 py-3 bg-slate-900 border border-slate-700 rounded-xl text-white tracking-widest text-center"
          required
        />

        <input
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          placeholder="Room password (if required)"
          className="w-full px-4 py-3 bg-slate-900 border border-slate-700 rounded-xl text-white"
        />

        <button
          type="submit"
          disabled={loading}
          className="w-full py-3 bg-emerald-500 hover:bg-emerald-400 disabled:bg-slate-700 text-slate-900 font-semibold rounded-xl"
        >
          {loading ? 'Joining...' : 'Join Room'}
        </button>

        <Link
          to="/"
          className="block text-center text-sm text-slate-400 hover:text-white"
        >
          Cancel
        </Link>
      </form>
    </div>
  )
}
