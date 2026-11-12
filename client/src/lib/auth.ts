export async function fetchUser() {
  const res = await fetch('/api/me', {
    credentials: 'include',
  })
  if (!res.ok) throw new Error('Unauthorized')
  return res.json()
}

export async function isLoggedIn() {
  const res = await fetch('/api/me', {
    credentials: 'include',
  })
  if (res.ok === false) {
    return { ok: false }
  } else {
    return { ok: true, redirectTo: '/rooms' }
  }
}
