import { fetchUser } from '#/lib/auth.ts'
import {
  createFileRoute,
  Link,
  redirect,
  useRouter,
} from '@tanstack/react-router'
import React from 'react'

export const Route = createFileRoute('/chat')({
  beforeLoad: async ({ location }) => {
    try {
      const user = await fetchUser()
      return { user }
    } catch (error) {
      throw redirect({
        to: '/login',
        search: {
          redirect: location.href,
        },
      })
    }
  },
  component: RouteComponent,
  loader: ({ context }) => {
    const { user } = context
    return { user }
  },
  pendingComponent: () => {
    return (
      <div className="min-h-screen bg-slate-900 text-slate-50 flex items-center justify-center p-6">
        Loading chat...
      </div>
    )
  },
})

type ChatMessage =
  | { type: 'chat'; username: string; content: string }
  | { type: 'system'; content: string }

function RouteComponent() {
  const data = Route.useLoaderData()
  const [messages, setMessages] = React.useState<ChatMessage[]>([])
  const [input, setInput] = React.useState('')
  const [username, setUsername] = React.useState(data.user.username)
  const [hasJoined, setHasJoined] = React.useState(false)
  const [onlineUsers, setOnlineUsers] = React.useState<string[]>([])
  const [connectionStatus, setConnectionStatus] = React.useState<
    'connecting' | 'connected' | 'disconnected' | 'reconnecting'
  >('connecting')
  const [typingUsers, setTypingUsers] = React.useState<string[]>([])
  const [roomId, setRoomId] = React.useState('general')

  // available room
  const ROOMS = [
    { id: 'general', name: 'General' },
    { id: 'random', name: 'Random' },
    { id: 'gaming', name: 'Gaming' },
  ]

  const ws = React.useRef<WebSocket | null>(null)
  const reconnectionAttempt = React.useRef(0)
  const shouldReconnect = React.useRef(true)
  const hasJoinedRef = React.useRef(false)
  const usernameRef = React.useRef(username)
  const messagesEndRef = React.useRef<HTMLDivElement>(null)
  const router = useRouter()
  // Auto scroll to bottom
  React.useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' })
  }, [messages])

  const connect = () => {
    if (ws.current) {
      ws.current.close()
    }

    const wsProtocol = window.location.protocol === 'https' ? 'wss:' : 'ws:'
    const wsHost = window.location.hostname
    const socket = new WebSocket(`${wsProtocol}//${wsHost}:3001/ws/${roomId}`)

    setConnectionStatus(
      reconnectionAttempt.current > 0 ? 'reconnecting' : 'connecting',
    )

    socket.onopen = () => {
      console.log('WebScoket connected to roomId:', roomId)
      setConnectionStatus('connected')
      reconnectionAttempt.current = 0

      // If user already joined before, re-join automatically
      // if (hasJoinedRef.current && usernameRef.current) {
      //   hasJoinedRef.current = true
      //   socket.send(
      //     JSON.stringify({
      //       type: 'join',
      //       username: usernameRef.current,
      //     }),
      //   )
      // }
    }

    socket.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data)

        if (msg.type === 'online_users') {
          setOnlineUsers(msg.users)
          return
        }
        if (msg.type === 'typing') {
          // don't show own typing

          if (msg.username === usernameRef.current) return
          setTypingUsers((prev) => {
            if (prev.includes(msg.username)) return prev
            return [...prev, msg.username]
          })

          setTimeout(() => {
            setTypingUsers((prev) => prev.filter((u) => u !== msg.username))
          }, 2500)
          return
        }
        setMessages((prev) => [...prev, msg])
      } catch (e) {
        console.log('Failed to parse message', e)
      }
    }

    socket.onclose = () => {
      console.log('WebSocket closed')
      setConnectionStatus('disconnected')
      ws.current = null

      if (!shouldReconnect.current) return

      // Exponential backoff: 1s,2s,4s,8s.... max 30s
      const delay = Math.min(1000 * 2 ** reconnectionAttempt.current, 30000)
      reconnectionAttempt.current += 1

      console.log(
        `Reconnecting in ${delay}ms... (attempt ${reconnectionAttempt.current})`,
      )

      setTimeout(() => {
        if (shouldReconnect.current) {
          connect()
        }
      }, delay)
    }
    socket.onerror = (err) => {
      console.error('WebSocket error', err)
    }

    ws.current = socket
  }
  React.useEffect(() => {
    shouldReconnect.current = false
    if (ws.current) {
      ws.current.onclose = null
      ws.current.close()
    }
    setMessages([])
    setOnlineUsers([])
    setTypingUsers([])
    // hasJoinedRef.current = false

    shouldReconnect.current = true
    reconnectionAttempt.current = 0
    connect()
  }, [roomId])

  const joinChat = () => {
    const name = username.trim()
    if (!name || !ws.current) return

    usernameRef.current = name
    hasJoinedRef.current = true
    setUsername(name)
    setHasJoined(true)
    const joinMsg = {
      type: 'join',
      username: username.trim(),
    }

    ws.current.send(JSON.stringify(joinMsg))
  }

  const sendMessage = () => {
    if (
      !input.trim() ||
      !ws.current ||
      ws.current.readyState !== WebSocket.OPEN
    )
      return

    const message: ChatMessage = {
      type: 'chat',
      username,
      content: input.trim(),
    }

    // send as JSON string
    ws.current.send(JSON.stringify(message))
    setInput('')
  }

  const handleTyping = () => {
    if (!ws.current || connectionStatus !== 'connected' || !username) return
    ws.current.send(
      JSON.stringify({
        type: 'typing',
      }),
    )
  }

  const handleLogout = async () => {
    const API_URL = import.meta.env.VITE_API_URL
    const res = await fetch(`http://${API_URL}/api/logout`, {
      method: 'POST',
      credentials: 'include',
    })
    if (!res.ok) {
      alert(res.statusText)
    } else {
      localStorage.removeItem('username')
      router.navigate({ to: '/login' })
    }
  }
  // if (!hasJoined) {
  //   return (
  //     <div className="min-h-screen bg-linear-to-br from-slate-900 via-slate-800 to-slate-900 flex items-center justify-center p-6">
  //       <div className="w-full max-w-sm space-y-6">
  //         <div className="text-center space-y-2">
  //           <h2 className="text-2xl font-bold text-white">Join the Chat</h2>
  //           <p className="text-slate-400 text-sm">
  //             Choose a username to continue
  //           </p>
  //         </div>
  //
  //         <div className="space-y-4">
  //           <input
  //             value={username}
  //             onChange={(e) => setUsername(e.target.value)}
  //             placeholder="Your name..."
  //             className="w-full px-4 py-3 bg-slate-800 border border-slate-700 rounded-xl text-white placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500 transition"
  //             onKeyDown={(e) => e.key === 'Enter' && joinChat()}
  //             autoFocus
  //           />
  //
  //           <button
  //             onClick={joinChat}
  //             disabled={!username.trim()}
  //             className="w-full py-3 bg-emerald-500 hover:bg-emerald-400 disabled:bg-slate-700 disabled:text-slate-500 text-slate-900 font-semibold rounded-xl transition-all duration-200"
  //           >
  //             Join Chat
  //           </button>
  //         </div>
  //
  //         <div className="text-center">
  //           <Link
  //             to="/"
  //             className="text-sm text-slate-400 hover:text-white transition"
  //           >
  //             ← Back to Home
  //           </Link>
  //         </div>
  //       </div>
  //     </div>
  //   )
  // }

  return (
    <div className="min-h-screen bg-slate-900 flex flex-col">
      <header className="border-b border-slate-800 bg-slate-900/80 backdrop-blur-sm sticky top-0 z-10 ">
        <div className="mx-auto max-w-2xl px-4 py-2">
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-lg font-semibold text-white">Chat Room</h1>
              <div className="flex items-center gap-2">
                <p className="text-xs text-slate-400">
                  Logged in as <span className="font-bold"> {username}</span>
                </p>
                <div className="flex items-center gap-2">
                  <span
                    className={`inline-flex items-center gap-1.5 text-xs font-medium px-2.5 py-1 rounded-full ${
                      connectionStatus === 'connected'
                        ? 'bg-emerald-500/10 text-emerald-400'
                        : connectionStatus === 'reconnecting' ||
                            connectionStatus === 'connecting'
                          ? 'bg-amber-500/10 text-amber-400'
                          : 'bg-red-500/10 text-red-400'
                    }`}
                  >
                    <span
                      className={`w-1.5 h-1.5 rounded-full ${
                        connectionStatus === 'connected'
                          ? 'bg-emerald-400'
                          : connectionStatus === 'reconnecting' ||
                              connectionStatus === 'connecting'
                            ? 'bg-amber-400 animate-pulse'
                            : 'bg-red-400'
                      }`}
                    />
                    {connectionStatus === 'connected' && 'Connected'}
                    {connectionStatus === 'connecting' && 'Connecting...'}
                    {connectionStatus === 'reconnecting' && 'Reconnecting...'}
                    {connectionStatus === 'disconnected' && 'Disconnected'}
                  </span>
                </div>
              </div>
              <div className="flex gap-2">
                {ROOMS.map((room) => (
                  <button
                    key={room.id}
                    onClick={() => setRoomId(room.id)}
                    className={`text-xs px-3 py-1.5 rounded-full transition ${
                      roomId === room.id
                        ? 'bg-emerald-500 text-slate-900 font-medium'
                        : 'bg-slate-800 text-slate-400 hover:bg-slate-700'
                    }`}
                  >
                    {room.name}
                  </button>
                ))}
              </div>
            </div>
            <button
              className="px-2 py-1 rounded-lg bg-red-400 hover:bg-red-400/90 text-white"
              onClick={handleLogout}
            >
              Logout
            </button>
          </div>
        </div>
      </header>

      <main className="flex-1 overflow-y-auto">
        <div className="max-w-2xl mx-auto px-4 py-6 space-y-4">
          {messages.length === 0 && (
            <div className="text-center text-slate-500 py-12">
              No message yet. Say hello!
            </div>
          )}
          <div className="mb-4 px-1">
            <div className="text-xs font-medium text-slate-400 mb-2">
              Online ({onlineUsers.length})
            </div>
            <div className="flex flex-wrap gap-2">
              {onlineUsers.map((user) => (
                <span
                  key={user}
                  className={`text-xs px-2.5 py-1 rounded-full ${
                    user === username
                      ? 'bg-emerald-500/20 text-emerald-400'
                      : 'bg-slate-800 text-slate-300'
                  }`}
                >
                  {user === username ? `${user} (you)` : user}
                </span>
              ))}
            </div>
          </div>
          {messages.map((msg, i) => {
            if (msg.type === 'system') {
              return (
                <div key={i} className="flex justify-center my-3">
                  <span className="text-xs text-slate-500 bg-slate-800/60 px-3 py-1 rounded-full">
                    {msg.content}
                  </span>
                </div>
              )
            }

            const isMe = msg.username === username
            console.log(msg.username)
            return (
              <div
                key={i}
                className={`flex ${isMe ? 'justify-end' : 'justify-start'}`}
              >
                <div
                  className={`max-w-[80%] rounded-2xl px-4 py-2.5 ${
                    isMe
                      ? 'bg-emerald-500 text-slate-900 rounded-br-md'
                      : 'bg-slate-800 text-slate-100 rounded-bl-md'
                  }`}
                >
                  {!isMe && (
                    <div className="text-xs font-medium text-emerald-400 mb-1">
                      {msg.username}
                    </div>
                  )}
                  <p className="text-sm leading-relaxed">{msg.content}</p>
                </div>
              </div>
            )
          })}
          <div ref={messagesEndRef} />
        </div>
      </main>
      <div className="max-w-2xl mx-auto px-4 py-4">
        {typingUsers.length > 0 && (
          <div className="text-xs text-slate-400 mb-2 px-1 animate-pulse">
            {typingUsers.length === 1
              ? `${typingUsers[0]} is typing...`
              : `${typingUsers.join(', ')} as typing...`}
          </div>
        )}
      </div>
      <footer className="border-t sticky bottom-0 border-slate-800 bg-slate-900/80 backdrop-blur-sm">
        <div className="max-w-2xl mx-auto px-4 py-4">
          <div className="flex gap-3">
            <input
              value={input}
              onChange={(e) => {
                setInput(e.target.value)
                handleTyping()
              }}
              placeholder="type a message"
              className="flex-1 px-4 py-3 bg-slate-800 border border-slate-700 rounded-xl text-white placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500 transition"
              onKeyDown={(e) => e.key === 'Enter' && sendMessage()}
            />
            <button
              onClick={sendMessage}
              disabled={!input.trim() || connectionStatus !== 'connected'}
              className="px-5 py-3 bg-emerald-500 hover:bg-emerald-400 disabled:bg-slate-700 disabled:text-slate-500 text-slate-900 font-semibold rounded-xl transition-all duration-200"
            >
              Send
            </button>
          </div>
          <div className="mt-3 text-center">
            <Link
              to="/"
              className="text-xs text-slate-500 hover:text-slate-400 transition"
            >
              ← Leave chat
            </Link>
          </div>
        </div>
      </footer>
    </div>
  )
}
