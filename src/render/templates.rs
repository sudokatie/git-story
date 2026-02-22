// D3.js v7 minified - embedded for self-contained output
// This is a subset with core functionality needed for the visualization
pub const D3_MIN: &str = include_str!("d3.min.js");

pub const HTML_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en" data-theme="{{ theme }}">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{{ name }} - Git Story</title>
    <style>
        :root {
            --bg-color: {{ bg_color }};
            --surface-color: {{ surface_color }};
            --text-color: {{ text_color }};
            --accent-color: {{ accent_color }};
            --border-color: {% if theme == "dark" %}#30363d{% else %}#d0d7de{% endif %};
            --muted-color: {% if theme == "dark" %}#8b949e{% else %}#57606a{% endif %};
            --success-color: #238636;
            --release-color: #f0883e;
        }
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: var(--bg-color);
            color: var(--text-color);
            line-height: 1.6;
        }
        .container { max-width: 1400px; margin: 0 auto; padding: 2rem; }
        h1 { color: var(--accent-color); font-size: 2.5rem; margin-bottom: 0.5rem; }
        h2 { color: var(--muted-color); font-size: 1.5rem; margin: 2rem 0 1rem; border-bottom: 1px solid var(--border-color); padding-bottom: 0.5rem; }
        
        /* Controls */
        .controls { display: flex; gap: 1rem; margin: 1rem 0; flex-wrap: wrap; align-items: center; }
        .controls input, .controls select, .controls button {
            background: var(--surface-color); border: 1px solid var(--border-color); color: var(--text-color);
            padding: 0.5rem 1rem; border-radius: 6px; font-size: 0.875rem;
        }
        .controls input:focus, .controls select:focus { outline: none; border-color: var(--accent-color); }
        .controls button { cursor: pointer; }
        .controls button:hover { background: var(--border-color); }
        .controls button.active { background: var(--success-color); border-color: var(--success-color); }
        
        /* Stats */
        .stats { display: flex; gap: 2rem; margin: 1rem 0; flex-wrap: wrap; }
        .stat { background: var(--surface-color); padding: 1rem 1.5rem; border-radius: 6px; border: 1px solid var(--border-color); }
        .stat-value { font-size: 2rem; font-weight: bold; color: var(--accent-color); }
        .stat-label { color: var(--muted-color); font-size: 0.875rem; }
        
        /* Timeline */
        #timeline { width: 100%; height: 350px; background: var(--surface-color); border-radius: 6px; margin: 1rem 0; position: relative; overflow: hidden; }
        .bar { cursor: pointer; transition: opacity 0.2s; }
        .bar:hover { opacity: 0.8; }
        .bar.dimmed { opacity: 0.3; }
        .axis text { fill: var(--muted-color); font-size: 11px; }
        .axis path, .axis line { stroke: var(--border-color); }
        .release-marker { stroke: var(--release-color); stroke-width: 2; stroke-dasharray: 4,2; }
        .release-label { fill: var(--release-color); font-size: 10px; }
        .brush .selection { fill: var(--accent-color); fill-opacity: 0.3; stroke: var(--accent-color); }
        
        /* Tooltip */
        .tooltip { 
            position: absolute; background: var(--surface-color); border: 1px solid var(--border-color); 
            padding: 0.75rem; border-radius: 6px; pointer-events: none; 
            font-size: 0.875rem; z-index: 100; max-width: 300px;
            box-shadow: 0 4px 12px rgba(0,0,0,0.4);
        }
        .tooltip-title { font-weight: bold; color: var(--accent-color); margin-bottom: 0.5rem; }
        .tooltip-row { display: flex; justify-content: space-between; gap: 1rem; }
        .tooltip-label { color: var(--muted-color); }
        
        /* Panels */
        .panels { display: grid; grid-template-columns: 1fr 1fr; gap: 2rem; margin-top: 2rem; }
        @media (max-width: 900px) { .panels { grid-template-columns: 1fr; } }
        
        /* Chapters */
        .chapter { background: var(--surface-color); padding: 1rem; border-radius: 6px; margin: 0.5rem 0; border-left: 3px solid var(--accent-color); cursor: pointer; transition: background 0.2s; }
        .chapter:hover { background: var(--border-color); }
        .chapter.active { border-color: var(--success-color); }
        .chapter-header { display: flex; justify-content: space-between; align-items: center; }
        .chapter-type { color: var(--accent-color); font-weight: bold; text-transform: uppercase; font-size: 0.75rem; }
        .chapter-dates { color: var(--muted-color); font-size: 0.875rem; }
        .chapter-label { color: var(--release-color); font-size: 0.75rem; }
        .chapter-stats { color: var(--muted-color); font-size: 0.875rem; margin-top: 0.5rem; }
        
        /* Contributors */
        .contributor { display: flex; justify-content: space-between; padding: 0.75rem 0; border-bottom: 1px solid var(--border-color); cursor: pointer; transition: background 0.2s; }
        .contributor:hover { background: var(--surface-color); margin: 0 -0.5rem; padding: 0.75rem 0.5rem; border-radius: 4px; }
        .contributor:last-child { border-bottom: none; }
        .contributor.active { background: var(--success-color); margin: 0 -0.5rem; padding: 0.75rem 0.5rem; border-radius: 4px; }
        .contributor-name { font-weight: 500; }
        .contributor-stats { color: var(--muted-color); font-size: 0.875rem; }
        
        /* Footer */
        footer { margin-top: 3rem; padding-top: 1rem; border-top: 1px solid var(--border-color); color: var(--muted-color); font-size: 0.875rem; text-align: center; }
    </style>
</head>
<body>
    <div class="container">
        <h1>{{ name }}</h1>
        <p style="color: var(--muted-color);">A visual story of this repository's evolution</p>
        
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
        <div class="controls">
            <input type="text" id="search" placeholder="Search commits...">
            <button id="reset-btn">Reset View</button>
            <button id="export-svg">Export SVG</button>
            <span style="color: var(--muted-color); font-size: 0.875rem;">Click contributors or chapters to filter. Drag on timeline to zoom.</span>
        </div>
        <div id="timeline"></div>
        
        <div class="panels">
            <div>
                <h2>The Story</h2>
                <div id="chapters-list">
                {% for chapter in chapters %}
                <div class="chapter" data-start="{{ chapter.start_date }}" data-end="{{ chapter.end_date }}">
                    <div class="chapter-header">
                        <span class="chapter-type">{{ chapter.chapter_type }}</span>
                        <span class="chapter-dates">{{ chapter.start_date }} to {{ chapter.end_date }}</span>
                    </div>
                    {% if chapter.label %}<div class="chapter-label">{{ chapter.label }}</div>{% endif %}
                    <p style="margin: 0.5rem 0;">{{ chapter.description }}</p>
                    <div class="chapter-stats">{{ chapter.commits }} commits by {{ chapter.authors | length }} authors (+{{ chapter.insertions }} / -{{ chapter.deletions }})</div>
                </div>
                {% endfor %}
                </div>
            </div>
            
            <div>
                <h2>Contributors</h2>
                <div id="contributors-list">
                {% for contrib in contributors %}
                <div class="contributor" data-author="{{ contrib.name }}">
                    <span class="contributor-name">{{ contrib.name }}</span>
                    <span class="contributor-stats">{{ contrib.commits }} commits (+{{ contrib.insertions }} / -{{ contrib.deletions }})</span>
                </div>
                {% endfor %}
                </div>
            </div>
        </div>
    </div>
    
    <footer>
        Generated by git-story {{ version }} on {{ generated_at }}
    </footer>
    
    <div class="tooltip" style="display: none;"></div>
    
    <script>{{ d3_script | safe }}</script>
    <script>
        const data = {{ timeline_json | safe }};
        const releases = {{ releases_json | safe }};
        
        // State
        let activeAuthor = null;
        let activeDateRange = null;
        let searchTerm = '';
        
        // Dimensions
        const margin = { top: 30, right: 30, bottom: 50, left: 60 };
        const container = document.getElementById('timeline');
        const width = container.clientWidth - margin.left - margin.right;
        const height = 350 - margin.top - margin.bottom;
        
        // Tooltip
        const tooltip = d3.select('.tooltip');
        
        // Create SVG
        const svg = d3.select('#timeline')
            .append('svg')
            .attr('width', width + margin.left + margin.right)
            .attr('height', height + margin.top + margin.bottom)
            .append('g')
            .attr('transform', `translate(${margin.left},${margin.top})`);
        
        if (data.length > 0) {
            // Scales
            const x = d3.scaleBand()
                .domain(data.map(d => d.start_date))
                .range([0, width])
                .padding(0.1);
            
            const y = d3.scaleLinear()
                .domain([0, d3.max(data, d => d.commits) * 1.1])
                .nice()
                .range([height, 0]);
            
            // Color scale for authors
            const colorScale = d3.scaleOrdinal(d3.schemeTableau10);
            
            // X axis
            const xAxis = svg.append('g')
                .attr('class', 'axis x-axis')
                .attr('transform', `translate(0,${height})`)
                .call(d3.axisBottom(x).tickValues(x.domain().filter((d, i) => i % Math.max(1, Math.ceil(data.length / 12)) === 0)))
                .selectAll('text')
                .attr('transform', 'rotate(-45)')
                .style('text-anchor', 'end');
            
            // Y axis
            svg.append('g')
                .attr('class', 'axis y-axis')
                .call(d3.axisLeft(y).ticks(5));
            
            // Y axis label
            svg.append('text')
                .attr('transform', 'rotate(-90)')
                .attr('y', -45)
                .attr('x', -height / 2)
                .attr('fill', '#8b949e')
                .attr('text-anchor', 'middle')
                .attr('font-size', '12px')
                .text('Commits');
            
            // Bars
            const bars = svg.selectAll('.bar')
                .data(data)
                .join('rect')
                .attr('class', 'bar')
                .attr('x', d => x(d.start_date))
                .attr('y', d => y(d.commits))
                .attr('width', x.bandwidth())
                .attr('height', d => height - y(d.commits))
                .attr('fill', d => {
                    const authors = Array.from(d.authors || []);
                    return authors.length > 0 ? colorScale(authors[0]) : '#58a6ff';
                })
                .on('mouseover', (event, d) => {
                    const authors = Array.from(d.authors || []);
                    tooltip.style('display', 'block')
                        .html(`
                            <div class="tooltip-title">${d.start_date}</div>
                            <div class="tooltip-row"><span class="tooltip-label">Commits:</span> ${d.commits}</div>
                            <div class="tooltip-row"><span class="tooltip-label">Authors:</span> ${authors.length}</div>
                            <div class="tooltip-row"><span class="tooltip-label">Lines:</span> +${d.insertions} / -${d.deletions}</div>
                        `);
                })
                .on('mousemove', (event) => {
                    tooltip
                        .style('left', (event.pageX + 10) + 'px')
                        .style('top', (event.pageY - 10) + 'px');
                })
                .on('mouseout', () => {
                    tooltip.style('display', 'none');
                });
            
            // Release markers
            const releaseData = releases.filter(r => {
                const date = r.date.split('T')[0];
                return data.some(d => d.start_date === date || d.end_date === date);
            });
            
            releaseData.forEach(r => {
                const date = r.date.split('T')[0];
                const xPos = x(date);
                if (xPos !== undefined) {
                    svg.append('line')
                        .attr('class', 'release-marker')
                        .attr('x1', xPos + x.bandwidth() / 2)
                        .attr('x2', xPos + x.bandwidth() / 2)
                        .attr('y1', 0)
                        .attr('y2', height);
                    
                    svg.append('text')
                        .attr('class', 'release-label')
                        .attr('x', xPos + x.bandwidth() / 2)
                        .attr('y', -5)
                        .attr('text-anchor', 'middle')
                        .text(r.version);
                }
            });
            
            // Brush for date selection
            const brush = d3.brushX()
                .extent([[0, 0], [width, height]])
                .on('end', (event) => {
                    if (!event.selection) {
                        activeDateRange = null;
                        updateFilters();
                        return;
                    }
                    const [x0, x1] = event.selection;
                    const selectedDates = data.filter(d => {
                        const pos = x(d.start_date);
                        return pos >= x0 && pos <= x1;
                    }).map(d => d.start_date);
                    
                    if (selectedDates.length > 0) {
                        activeDateRange = [selectedDates[0], selectedDates[selectedDates.length - 1]];
                        updateFilters();
                    }
                });
            
            svg.append('g')
                .attr('class', 'brush')
                .call(brush);
            
            // Filter functions
            function updateFilters() {
                bars.classed('dimmed', d => {
                    if (activeAuthor) {
                        const authors = Array.from(d.authors || []);
                        if (!authors.some(a => a.toLowerCase().includes(activeAuthor.toLowerCase()))) {
                            return true;
                        }
                    }
                    if (activeDateRange) {
                        if (d.start_date < activeDateRange[0] || d.start_date > activeDateRange[1]) {
                            return true;
                        }
                    }
                    return false;
                });
            }
            
            // Contributor click
            document.querySelectorAll('.contributor').forEach(el => {
                el.addEventListener('click', () => {
                    const author = el.dataset.author;
                    if (activeAuthor === author) {
                        activeAuthor = null;
                        el.classList.remove('active');
                    } else {
                        document.querySelectorAll('.contributor').forEach(e => e.classList.remove('active'));
                        activeAuthor = author;
                        el.classList.add('active');
                    }
                    updateFilters();
                });
            });
            
            // Chapter click
            document.querySelectorAll('.chapter').forEach(el => {
                el.addEventListener('click', () => {
                    const start = el.dataset.start;
                    const end = el.dataset.end;
                    if (activeDateRange && activeDateRange[0] === start && activeDateRange[1] === end) {
                        activeDateRange = null;
                        el.classList.remove('active');
                        svg.select('.brush').call(brush.move, null);
                    } else {
                        document.querySelectorAll('.chapter').forEach(e => e.classList.remove('active'));
                        activeDateRange = [start, end];
                        el.classList.add('active');
                    }
                    updateFilters();
                });
            });
            
            // Reset button
            document.getElementById('reset-btn').addEventListener('click', () => {
                activeAuthor = null;
                activeDateRange = null;
                searchTerm = '';
                document.getElementById('search').value = '';
                document.querySelectorAll('.contributor, .chapter').forEach(e => e.classList.remove('active'));
                svg.select('.brush').call(brush.move, null);
                updateFilters();
            });
            
            // Export SVG
            document.getElementById('export-svg').addEventListener('click', () => {
                const svgEl = document.querySelector('#timeline svg');
                const serializer = new XMLSerializer();
                const svgStr = serializer.serializeToString(svgEl);
                const blob = new Blob([svgStr], { type: 'image/svg+xml' });
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = '{{ name }}-timeline.svg';
                a.click();
                URL.revokeObjectURL(url);
            });
            
            // Search
            document.getElementById('search').addEventListener('input', (e) => {
                searchTerm = e.target.value.toLowerCase();
                // Search in commit messages would require more data
                // For now, this is a placeholder
            });
        }
    </script>
</body>
</html>"#;
