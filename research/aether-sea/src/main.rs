//! Phase III. All numerical experiments are executable offline.
#![forbid(unsafe_code)]
mod lab;
use std::{error::Error, io};

const HELP: &str = "sea  |  an optical medium with moving phase boundaries

  sea recall source|course              local energy and unscheduled returns
  sea recall world|timeline            light reaching a self-starting eye
  sea recall spectra|twins             waveform, leakage and equal-motion controls
  sea recall histories [GROUP]         cross two old episodes or add a weak train
  sea recall past LR cue|LR [GROUP]    only the completed deposits, if any
  sea recall read [DIGITS [exact|near]]  infer an ordered history from stdin
  sea recall calibrate [CSV]           build the mixed library from histories
  sea recall scores [DIR]              test known and changed receiving conditions
  sea recall chain                     let a third body supply the entire prompt
  sea recall leak                      can a leak start the clock on its own?
  sea recall report [DOCS]             compile the offline Recall observatory
  sea recall measure CASE              eight local clock bins, if the eye finishes

  sea afterlight measure LR direct|reverse [CASE]
                                         eight paid receipts at a late observer
      CASE      settled (default), phase, level, eye, free, alias, off or see guide
  sea afterlight late LR lit|dark on|erase|off
                                         eight receipts in the original sea
  sea afterlight shared|gates           audit mixed light and exchange aperture schedules
  sea afterlight course|trials|waits    track radiation, matched currents and dark holds
  sea afterlight read [LIB [DIGITS [RULE]]]
      LIB       settled (default), eye, free, hold, phase or level
      RULE      exact (default), guard or shape
  sea afterlight calibrate|scores [DOCS] rebuild a library or judge unseen tapes
  sea afterlight report [DOCS]           compile the offline afterlight observatory
  sea afterlight envelope|shutters      equalize every pixel or trace a closing eye
  sea afterlight power|transfer         reduce the return and change only the source
  sea afterlight hosts|tails            cross the two pasts and follow complete emission

  sea backaction [course]|profiles      compare charged and undisturbed fields
  sea backaction run LR LAW SIDE DOSE ACTION [stop]
      LAW       instant, wave or fast
      SIDE      a, b or both
      DOSE      a local fraction in [0,1]
      ACTION    once, blind, train, bright, ask or reply
  sea backaction matrix|controls|long    forks, changes of law and extended runs
  sea backaction reach                   narrow the arc only after the strokes
  sea backaction equal                   match the total cost of ten exposures
  sea backaction stops|transfer          set tap counts or change the calibration
  sea backaction echo                    refine the new light after a blackout
  sea backaction dense                   inspect every solver step through 64
  sea backaction legacy                  charge the original fusion cell solver
  sea backaction cone|effects            causal front and conditional contrasts
  sea backaction receipts|trials         surviving records and recognition tests
  sea backaction blackout                admit fresh light after total extraction
  sea backaction feedback                repeat until the other input is resolved
  sea backaction measure LR a|b DOSE     actual deposits of one eye, wave law
  sea backaction read [DIGITS]           infer own and opposite past from stdin
  sea backaction report [DOCS]           compile the local offline observatory

  sea fusion [course]|profiles            spontaneous separation, fusion and return
  sea fusion scan|check                  alternatives, damping and resolution
  sea fusion traces|transport|cuts       optical history and passive provenance
  sea fusion trials|scores               independent preparations and mirror controls
  sea fusion episodes|futures            recurrence and equal-light interventions
  sea fusion trigger                    read on rising light without a schedule
  sea fusion grid                        independent finite-volume check
  sea fusion control [refine]            stop strain rate once after both strokes
  sea fusion measure LR MOMENT           one optical triple, e.g. +- fused
  sea fusion read [DIGITS [fold]]       infer a history from that triple on stdin
  sea fusion effects                     vary one history while holding the other
  sea fusion report [DOCS]               self-contained replay of measured results

  sea continuity [bare]|mist             evolve only the motion, without stored strain
  sea continuity shape                   curvature and current without optical gates
  sea continuity inherit                 infer the earlier crest's own spontaneous light
  sea continuity emit SEED parent|a|b|a-late|b-late
                                         sample at a local brightness crossing
  sea continuity recall                  read a single crossing from stdin
  sea continuity life|profiles           watch activity concentrate and divide
  sea continuity lineage                 one parent versus two bright islands at birth
  sea continuity record fork|pair a|b [TIME]
                                         a five-decimal exposure, default time 16
  sea continuity flow|exchange           account for the old motion in new crests
  sea continuity conditions|limits       vary the law, resolution and eye threshold
  sea continuity volume                  check the spectrum with phase cell fluxes
  sea continuity sight|cuts              light after opposed pulses and erasures
  sea continuity location|local_grid     preserve asymmetry inside or outside the peak
  sea continuity radiation|timing        collect all emitted light or offset two reads
  sea continuity blind|scores            single and joint readings on new trials
  sea continuity trace parent|a|b [HISTORY [TIME]]
                                         three local intensities, default forward
  sea continuity listen [FLOOR]          read one or two exposures on stdin
  sea continuity report [DOCS]           replay the numerical observations offline

  sea resonance [memory]                 a reunion versus an equally old stranger
  sea resonance stream                   score unscheduled encounters before contact
  sea resonance space|pulse              does affinity predict actual light transport?
  sea resonance indirect                 only receivers never meeting the source
  sea resonance twins|gain               two observers and the next blue flash
  sea resonance free                     unpaired encounters beginning at birth
  sea resonance double                   a single dark exchange in a lifted world
  sea resonance duration                 follow both shutters for 64 local intervals
  sea resonance runout                   follow the selected witness for 8192 intervals
  sea resonance witness|remnant [SEED]   the shutter and the light on both sides
  sea resonance trace a|b [remnant] [SEED]
                                         one observer, the six optical columns only
  sea resonance compare                  compare two concatenated traces on stdin
  sea resonance report [DOCS]            replay measured records offline
  sea origin [birth]                     contacts, binding and spontaneous clocks
  sea origin scale|bonds|leak|causal     locality, contact history and partial order
  sea origin release                     remove the lottery after a cold or warm start
  sea origin radar|sky|voices            isolated and overlapping reflections
  sea origin clocks                      try all rate conversions on triangles
  sea origin cover|twins                 test a connected double of the optical world
  sea origin trace [dawn|double|muted|sky|bare]
                                         six optical columns, no clock or address
  sea origin hear [FLOOR]                sound a world from a light trace on stdin
  sea origin service|silence             can a local clock diagnose a silent peer?
  sea origin beacon CASE [SEED]          live, pause, crash, shutter, delay, gone, frozen
  sea origin watch [FLOOR [MISSES]]      read the beacon trace on stdin
  sea origin report|figure [DOCS]        offline playback or a static record of silence

  sea frames [grid]                      turn wave and wind together on a square
  sea frames slide|body                  move the grid or follow two material clocks
  sea frames free|order                  let the medium move on local encounters
  sea frames continuous|recurrence       remove spatial sampling, compare intervals
  sea frames ensemble                    repeat on eight irregular material loops
  sea frames relays                      give each grain its own thread and two ports
  sea frames clocks|waits                test incompatible local clock conversions
  sea frames balance                     audit energies on an external time slice
  sea frames strips|surface|grains|signals
                                         field sections for offline playback
  sea frames report [DOCS]               print a self-contained replay of the records
  sea frames figure [DOCS]               print the recorded wait graph as SVG
  sea frames trace [WIND]                two launches, one sensor, local readings

  sea paradox [identity]                 can two clocks tell the materials apart?
  sea paradox voyage CASE [TRIAL [peers|audit]]
                                         just the raw clock readings from identity
                                         e.g. reference, add_heat, external_flash_energy
                                         trials original, held_out, refined or carried
  sea paradox modes|gravity|pressure     compression, mass and global constraints
  sea paradox wind|exterior|orbit        entrainment and optical tests
  sea paradox colours|transport|memory   dispersion and the frame of stress memory
  sea paradox contact|torque|heat        reciprocal force, fields and mode counts
  sea paradox recycle                    let heat flow back into the sea
  sea paradox cycle|intervals            clockwise and counterclockwise waves
  sea paradox ring [WIND [LAW [SPAN]]]   one dial in two launches, elastic by default
  sea paradox periods                    compare local periods from ring on stdin
  sea paradox calibrate|classes|witness  blind tests and two moving clocks
  sea paradox launch OUT [WIND [OFFSET]] prepare an optical pair in moving aether
  sea paradox atlas                      infer wind from calibrated local records
  sea paradox shadow|pulse               early effects of global constraints
  sea paradox release                    remove pressure at fixed speed or momentum
  sea paradox schedule                   audit timing and process boundaries
  sea paradox drift IN OUT STEPS [peers|audit]
                                         advance and emit local traces only
  sea paradox inspect IN                 read the stored physical fields
  sea paradox listen [RESOLUTION]        read two clocks from stdin
  sea paradox compare LEFT RIGHT [RESOLUTION]
                                         compare two records without seeing the seas

  sea dilemma                            light and a moving body in the same material
  sea dilemma limit [RHO G OMEGA L F PROBE]
                                         least relaxation time for amplitude F at L
                                         OMEGA and PROBE are angular frequencies
  sea dilemma modes|pulses|bodies|scale  wave dispersion, power transfer and drag
  sea dilemma trial RHO G TAU [STRAIN]   one constitutive law across all directions
  sea dilemma slow                       slow translation and a stationary control
  sea dilemma lifetime [fine]            cumulative loss and core survival
  sea dilemma windows|peers              moving pair and missing-core controls
  sea dilemma echo                       old clock reader with and without a partner
  sea dilemma launch OUT [AMPLITUDE]     prepare two moving clocks with an impulse
  sea dilemma inspect IN joint|split     optical relaxation inside and outside cores
  sea dilemma sail IN OUT SPAN joint|split [SEED]
                                         run two processes and read both clocks

  sea make OUT [SIDE] [RAMP]             initial cloud, defaults 50 and 0.25
  sea mist OUT [SIDE] [EPSILON] [SEED]   no preferred sites, defaults 50, 0.003, 101
  sea scatter                            unplaced holes and partition artifacts
  sea coast IN OUT SPAN [JOBS] [SEED]    asynchronous local processes, defaults 3 and 211
  sea inspect IN [pair]                  examine the present state
  sea field IN [pair]                    full spatial CSV

  sea clouds OUT [RAMP] [PHASE_B]        seed an optical pair, defaults 0.3 and 0
  sea pass IN OUT SPAN [SEED]            resume this pair, log only internal hands
  sea handoff                            late arrival and interrupted runs
  sea rise [RAMP] [PHASE_B]              two clouds grow clocks in separate processes
  sea hands [RAMP] [PHASE_B]             same birth, read only rotation and tilt
  sea origins                            unknown initial phases and rates
  sea genesis                            birth, exchange and missing-partner controls
  sea holes                              nucleation, resolution and losses
  sea recoil                             motion after optical pressure
  sea clocks                             optical time and silent controls
  sea speeds                             equal-speed and false-echo controls
  sea front                              measure sections of a luminous front
  sea white                              spectral response of four cores
  sea memory                             finite resolution and two histories
  sea wake                               four dials on two asynchronous strips
  sea remains                            field difference and broken mirror symmetry
  sea async                              direct neighbours and delayed links
  sea listen [RAMP] [along|across]       local optical readings
  sea separated                          independent workers' readings
  sea align                              infer an offset from readings on stdin

Run a measurement to produce CSV on stdout. The process experiments
use anonymous Unix socket pairs on macOS or Linux. Use the pair frame
when inspecting a file from clouds or pass. The frame is not saved.
State files contain only the current orientation and velocity at each site
and, for dilemma, the current natural differences on positive edges.";

type Check<T = ()> = Result<T, Box<dyn Error>>;

fn optional<T: std::str::FromStr>(
    args: &[String],
    index: usize,
    default: T,
) -> Result<T, Box<dyn Error>> {
    match args.get(index) {
        Some(v) => v.parse().map_err(|_| "invalid parameter".into()),
        None => Ok(default),
    }
}

fn run(args: &[String]) -> Check {
    let Some((cmd, tail)) = args.split_first() else {
        println!("{HELP}");
        return Ok(());
    };
    match (cmd.as_str(), tail) {
        ("help" | "-h" | "--help", []) => println!("{HELP}"),
        ("dilemma", args) => lab::dilemma::run(args)?,
        ("paradox", args) => lab::paradox::run(args)?,
        ("recall", args) => lab::backaction::afterlight::recall::run(args)?,
        ("afterlight", args) => lab::backaction::afterlight::run(args)?,
        ("backaction", args) => lab::backaction::run(args)?,
        ("fusion", args) => lab::fusion::run(args)?,
        ("continuity", args) => lab::continuity::run(args)?,
        ("resonance", args) => lab::resonance::run(args)?,
        ("origin", args) => lab::origin::run(args)?,
        ("frames", args) => lab::paradox::frames::run(args)?,
        ("mist", [out, rest @ ..]) if rest.len() <= 3 => lab::tank::mist(
            out,
            optional(rest, 0, 50)?,
            optional(rest, 1, 0.003)?,
            optional(rest, 2, 101)?,
        )?,
        #[cfg(unix)]
        ("scatter", []) => lab::scatter::compare()?,
        ("make", [out, rest @ ..]) if rest.len() <= 2 => {
            lab::tank::make(out, optional(rest, 0, 50)?, optional(rest, 1, 0.25)?)?
        }
        #[cfg(unix)]
        ("coast", [input, out, span, rest @ ..]) if rest.len() <= 2 => lab::tank::coast(
            input,
            out,
            span.parse()?,
            optional(rest, 0, 3)?,
            optional(rest, 1, 211)?,
        )?,
        ("inspect" | "field", [input]) => lab::tank::inspect(input, cmd == "field", false)?,
        ("inspect" | "field", [input, frame]) if frame == "pair" => {
            lab::tank::inspect(input, cmd == "field", true)?
        }
        #[cfg(unix)]
        ("clouds", [dest, rest @ ..]) if rest.len() <= 2 => {
            lab::partition::clouds(dest, optional(rest, 0, 0.30)?, optional(rest, 1, 0.)?)?
        }
        #[cfg(unix)]
        ("pass", [src, dest, span, rest @ ..]) if rest.len() <= 1 => {
            lab::partition::pass(src, dest, span.parse()?, optional(rest, 0, 211)?)?
        }
        #[cfg(unix)]
        ("handoff", []) => lab::partition::handoff()?,
        #[cfg(unix)]
        ("origins", []) => lab::partition::origins()?,
        #[cfg(unix)]
        ("rise" | "hands", args) if args.len() <= 2 => lab::partition::rise(
            optional(args, 0, 0.3)?,
            cmd == "hands",
            optional(args, 1, 0.)?,
        )?,
        #[cfg(unix)]
        ("genesis", []) => lab::partition::genesis()?,
        ("holes", []) => lab::holes::holes()?,
        ("recoil", []) => lab::holes::recoil()?,
        ("clocks", []) => lab::radar::clocks()?,
        ("listen", args) if args.len() <= 2 => {
            let across = match args.get(1).map(|s| s.as_str()).unwrap_or("along") {
                "along" => false,
                "across" => true,
                _ => return Err("use along or across".into()),
            };
            let r = lab::radar::record(lab::radar::Trial::new(optional(args, 0, 0.30)?, across))?;
            lab::radar::dump(&r.first, &r.second, false);
        }
        ("align", []) => lab::radar::align(io::stdin().lock())?,
        ("speeds", []) => lab::radar::speeds()?,
        ("front", []) => lab::front::fronts()?,
        #[cfg(unix)]
        ("async", []) => lab::partition::compare()?,
        #[cfg(unix)]
        ("separated", []) => lab::partition::dials()?,
        ("white", []) => lab::resolution::white()?,
        #[cfg(unix)]
        ("wake", []) => lab::resolution::wake()?,
        ("remains", []) => lab::resolution::remains()?,
        ("memory", []) => lab::resolution::memory()?,
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    #[cfg(unix)]
    if matches!(args.as_slice(),[op] if op=="__strip") {
        return if aether_sea::tide::worker().is_ok() {
            std::process::ExitCode::SUCCESS
        } else {
            std::process::ExitCode::FAILURE
        };
    }
    match run(&args) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sea: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
