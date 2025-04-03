describe('api', () => {
  it('should return hello world', async () => {
    const res = await fetch('http://localhost:8000/')
    const data = await res.json()
    expect(data).toEqual({
      message: 'Hello World',
    })
  })

  it('should return devup models', async () => {
    const res = await fetch('http://localhost:8000/devup-models')
    const data = await res.json()
    expect(data).toEqual(
      expect.arrayContaining(['Board', 'User', 'GlobalInfo']),
    )
  })
})
