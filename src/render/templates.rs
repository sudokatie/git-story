pub const HTML_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{{ name }} - Git Story</title>
    <script src="https://d3js.org/d3.v7.min.js"></script>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: #0d1117;
            color: #c9d1d9;
            line-height: 1.6;
        }
        .container { max-width: 1200px; margin: 0 auto; padding: 2rem; }
        h1 { color: #58a6ff; font-size: 2.5rem; margin-bottom: 0.5rem; }
        h2 { color: #8b949e; font-size: 1.5rem; margin: 2rem 0 1rem; border-bottom: 1px solid #21262d; padding-bottom: 0.5rem; }
        .stats { display: flex; gap: 2rem; margin: 1rem 0; }
        .stat { background: #161b22; padding: 1rem; border-radius: 6px; border: 1px solid #30363d; }
        .stat-value { font-size: 2rem; font-weight: bold; color: #58a6ff; }
        .stat-label { color: #8b949e; font-size: 0.875rem; }
        #timeline { width: 100%; height: 300px; background: #161b22; border-radius: 6px; margin: 1rem 0; }
        .chapter { background: #161b22; padding: 1rem; border-radius: 6px; margin: 0.5rem 0; border-left: 3px solid #58a6ff; }
        .chapter-type { color: #58a6ff; font-weight: bold; }
        .chapter-dates { color: #8b949e; font-size: 0.875rem; }
        .contributor { display: flex; justify-content: space-between; padding: 0.5rem 0; border-bottom: 1px solid #21262d; }
        .contributor:last-child { border-bottom: none; }
        .tooltip { position: absolute; background: #1f2428; border: 1px solid #30363d; padding: 0.5rem; border-radius: 4px; pointer-events: none; font-size: 0.875rem; }
    </style>
</head>
<body>
    <div class="container">
        <h1>{{ name }}</h1>
        <p style="color: #8b949e;">A visual story of this repository's evolution</p>
        
        <div class="stats">
            <div class="stat">
                <div class="stat-value">{{ total_commits }}</div>
                <div class="stat-label">Commits</div>
            </div>
            <div class="stat">
                <div class="stat-value">{{ total_contributors }}</div>
                <div class="stat-label">Contributors</div>
            </div>
            <div class="stat">
                <div class="stat-value">{{ chapters | length }}</div>
                <div class="stat-label">Chapters</div>
            </div>
            <div class="stat">
                <div class="stat-value">{{ releases | length }}</div>
                <div class="stat-label">Releases</div>
            </div>
        </div>
        
        <h2>Timeline</h2>
        <div id="timeline"></div>
        
        <h2>The Story</h2>
        {% for chapter in chapters %}
        <div class="chapter">
            <span class="chapter-type">{{ chapter.chapter_type }}</span>
            <span class="chapter-dates">{{ chapter.start_date }} to {{ chapter.end_date }}</span>
            <p>{{ chapter.description }}</p>
            <p style="color: #8b949e;">{{ chapter.commits }} commits</p>
        </div>
        {% endfor %}
        
        <h2>Contributors</h2>
        {% for contrib in contributors %}
        <div class="contributor">
            <span>{{ contrib.name }}</span>
            <span>{{ contrib.commits }} commits (+{{ contrib.insertions }} / -{{ contrib.deletions }})</span>
        </div>
        {% endfor %}
    </div>
    
    <script>
        const timeline = {{ timeline_json | safe }};
        
        const margin = { top: 20, right: 30, bottom: 40, left: 50 };
        const width = document.getElementById('timeline').clientWidth - margin.left - margin.right;
        const height = 300 - margin.top - margin.bottom;
        
        const svg = d3.select('#timeline')
            .append('svg')
            .attr('width', width + margin.left + margin.right)
            .attr('height', height + margin.top + margin.bottom)
            .append('g')
            .attr('transform', `translate(${margin.left},${margin.top})`);
        
        if (timeline.length > 0) {
            const x = d3.scaleBand()
                .domain(timeline.map(d => d.start_date))
                .range([0, width])
                .padding(0.1);
            
            const y = d3.scaleLinear()
                .domain([0, d3.max(timeline, d => d.commits)])
                .nice()
                .range([height, 0]);
            
            svg.append('g')
                .attr('transform', `translate(0,${height})`)
                .call(d3.axisBottom(x).tickValues(x.domain().filter((d, i) => i % Math.ceil(timeline.length / 10) === 0)))
                .selectAll('text')
                .attr('fill', '#8b949e')
                .attr('transform', 'rotate(-45)')
                .style('text-anchor', 'end');
            
            svg.append('g')
                .call(d3.axisLeft(y))
                .selectAll('text')
                .attr('fill', '#8b949e');
            
            svg.selectAll('.bar')
                .data(timeline)
                .join('rect')
                .attr('class', 'bar')
                .attr('x', d => x(d.start_date))
                .attr('y', d => y(d.commits))
                .attr('width', x.bandwidth())
                .attr('height', d => height - y(d.commits))
                .attr('fill', '#58a6ff')
                .attr('opacity', 0.8);
        }
    </script>
</body>
</html>"#;
