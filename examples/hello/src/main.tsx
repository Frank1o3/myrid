function App() {
  return (
    <main className="page">
      <h1>Hello from Myrid</h1>
      <p>This page was compiled from standard TSX.</p>
      <button onClick={() => document.body.dataset.myridClicked = "yes"}>Click me</button>
      {" "}
      <small>Build year: {new Date().getFullYear()}</small>
    </main>
  );
}
