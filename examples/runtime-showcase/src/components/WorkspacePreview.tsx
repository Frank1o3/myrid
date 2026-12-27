export function WorkspacePreview() {
  return (
    <div className="hero-visual" aria-label="Illustrative application workspace preview">
      <div className="visual-glow visual-glow-one" /><div className="visual-glow visual-glow-two" />
      <div className="floating-chip floating-chip-top"><span className="chip-pulse" /> SIGNAL CONNECTED</div>
      <div className="preview-window">
        <div className="window-bar">
          <div className="window-controls"><span /><span /><span /></div><span className="window-title">myrid / workspace</span><span className="window-status">LOCAL</span>
        </div>
        <div className="preview-layout">
          <aside className="preview-sidebar">
            <div className="mini-brand">m.</div><span className="sidebar-icon sidebar-icon-active">⌂</span><span className="sidebar-icon">▦</span><span className="sidebar-icon">⌘</span><span className="sidebar-icon">⚙</span><div className="sidebar-avatar">A</div>
          </aside>
          <div className="preview-content">
            <div className="preview-overline">YOUR WORKSPACE <span>/ OVERVIEW</span></div>
            <div className="preview-title-row"><div><p className="preview-greeting">Good morning, Alex.</p><p className="preview-subtitle">A clear view of what is moving.</p></div><span className="preview-date">TODAY <b>↗</b></span></div>
            <div className="preview-stat-grid">
              <div className="preview-stat"><span>ACTIVE COMPONENTS</span><strong>28</strong><small><i /> All systems ready</small></div>
              <div className="preview-stat preview-stat-accent"><span>LIVE SIGNALS</span><strong>1,204</strong><small>↑ 12% this week</small></div>
            </div>
            <div className="preview-lower-grid">
              <div className="preview-chart-card">
                <div className="chart-heading"><span>Reactive activity</span><small>LAST 7 DAYS</small></div>
                <div className="chart-bars"><span className="chart-bar bar-one" /><span className="chart-bar bar-two" /><span className="chart-bar bar-three" /><span className="chart-bar bar-four" /><span className="chart-bar bar-five" /><span className="chart-bar bar-six" /><span className="chart-bar bar-seven" /></div>
                <div className="chart-labels"><span>MON</span><span>WED</span><span>FRI</span><span>SUN</span></div>
              </div>
              <div className="preview-activity">
                <div className="chart-heading"><span>Recent activity</span><small>LIVE</small></div>
                <div className="activity-row"><i className="activity-dot dot-violet" /><span>State updated</span><b>now</b></div>
                <div className="activity-row"><i className="activity-dot dot-mint" /><span>View mounted</span><b>2m</b></div>
                <div className="activity-row"><i className="activity-dot dot-orange" /><span>Effect cleaned</span><b>5m</b></div>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div className="floating-chip floating-chip-bottom"><span className="chip-check">✓</span> DOM UPDATED</div>
    </div>
  );
}
