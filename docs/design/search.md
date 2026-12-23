# Hybrid Search & Decision Layer (`moth`)

> **Status:** `[Planned]`

## 1. Dynamic Mode Switching (SPTT)

`moth` dynamically routes each node between tactical CPU search and strategic GPU DAG search based on position volatility:

- **Tactical Mode (CPU PVS + Quiescence):** Triggered when the side to move is in check, high-value captures/promotions exist, or static threat deltas exceed a volatility threshold. Runs a fast, bounded-depth PVS with alpha-beta pruning, LMR, and Quiescence using `eval-cpu` to resolve forced tactics and blunders in nanoseconds.
- **Strategic Mode (DAG PUCT + GPU):** Used for quiet, complex, or positional nodes. Expands the lock-free DAG and queries `eval-gpu` for multi-head guidance.

## 2. DAG Selection Formula (Uncertainty + Search-Contempt)

For an interior strategic node $s$, the worker selects outgoing edge $a$ maximizing:

$$U(s, a) = Q_{\text{eff}}(s, a) + c_{\text{puct}}(N_s) \cdot P_{\text{eng}}(s, a) \cdot \frac{\sqrt{N_s}}{1 + N(s, a)} \cdot \left(1 + \gamma \cdot \sigma(s, a)\right)$$

Where:
- $N_s$ is total visits to $s$, $N(s, a)$ is edge-specific visits (`DagEdge::visits`).
- $P_{\text{eng}}(s, a)$ is `engine_policy` from `eval-gpu`.
- $\sigma(s, a)$ is the `Uncertainty` of the child node (prioritizing unstable branches where deeper search yields the highest information gain).
- $Q_{\text{eff}}(s, a)$ incorporates **Search-Contempt** ($\kappa$) and **MLH**:

$$Q_{\text{eff}}(s, a) = W(s, a) + (0.5 - \kappa) \cdot D(s, a) + \beta_{\text{mlh}} \cdot f_{\text{mlh}}(W, L, \text{MLH})$$

- Setting $\kappa > 0$ penalizes draws, steering the search toward asymmetrical, fighting positions.
- $f_{\text{mlh}}$ rewards shorter `MLH` when winning ($W > L$) and longer `MLH` when losing ($L > W$).

## 3. Certainty Propagation

Whenever a terminal state (checkmate, stalemate, 50-move draw, repetition, or tablebase hit) is reached:
- `DagNode::meta.proven_state` is atomically set to `ProvenWin`, `ProvenDraw`, or `ProvenLoss`.
- During backpropagation, a parent node becomes:
  - `ProvenWin` if **any** child is `ProvenLoss` (from the child's perspective).
  - `ProvenLoss` if **all** children are `ProvenWin`.
  - `ProvenDraw` if all children are resolved and the best is `ProvenDraw`.
- Proven edges are immediately skipped by PUCT selection, eliminating wasted visits on solved subtrees.

## 4. Gumbel Sequential Halving at the Root

Standard PUCT requires hundreds of visits to guarantee policy improvement at the root. For low-budget searches (bullet, blitz, live analysis), the root node uses **Gumbel Sequential Halving**:
1. Sample top-$k$ candidate moves using Gumbel noise added to `EnginePolicy` logits (or deterministic top-$k$ in deterministic mode).
2. Divide the simulation budget into $\lceil \log_2 k \rceil$ phases, halving the active candidate set after each phase based on completed $Q$-values.
3. Guarantees mathematically sound move selection even at 16–64 simulations.

## 5. Adaptive Move Selection (Objective vs. Practical)

At the end of the search, the root selects the final move $m$ using a configurable utility function controlled by $\alpha \in [0, 1]$:

$$\text{Score}(m) = (1 - \alpha) \cdot \mathbb{E}[\text{WDL}_{\text{obj}}(m)] + \alpha \cdot \text{TrapScore}(m)$$

### `TrapScore(m)` Definition
Measures the expected blunder magnitude of a human opponent responding to move $m$:

$$\text{TrapScore}(m) = \sum_{r \in \text{Replies}(m)} P_{\text{human}}(r \mid m) \cdot \max\Big(0,\ \mathbb{E}[\text{WDL}_{\text{obj}}(m)] - \mathbb{E}[\text{WDL}_{\text{obj}}(m, r)]\Big)$$

- **Objective Guardrail:** Moves where $\mathbb{E}[\text{WDL}_{\text{obj}}(m)] < \max_{m'} \mathbb{E}[\text{WDL}_{\text{obj}}(m')] - \delta_{\text{max}}$ are filtered out before applying `TrapScore`. The engine never plays unsound hope-chess; it chooses the most practically difficult move among objectively sound candidates.
- **$\alpha = 0$:** Pure engine strength (default for SPRT and engine matches).
- **$\alpha \in [0.2, 0.6]$:** Predatory / practical mode for human play and opening prep.
