/** The CSS VW T2 bus, with its lower body painted `color`. */
export default function Bus({ color }: { color: string }) {
    const paint = color ? { background: color } : undefined;

    return (
        <div className="bus relative bus--full bus--top-white bus--bottom-love">
            <div className="bus-body">
                <div className="bus__body--top roof" />
                <div className="bus__body--top side-top" />
                <div className="bus__body--top side-top side-top--right" />
                <div className="bus__body--top gutter" />
                <div className="bus__body--top gutter gutter--right" />
                <div className="bus__body--top mid-top" />
                <div className="bus__body--top bump" />
                <div className="bus__body--bottom front" style={paint} />
                <div className="bus__body--bottomx front-middle" />
                <div className="bus__body--bottomx front-middle--bottom" />
                <div className="bus__body--bottomx grill">
                    <div className="grill__hole" />
                    <div className="grill__hole grill__hole--right" />
                </div>
            </div>

            <div className="mirrors">
                <div className="mirror-l">
                    <div className="mirror-glass" />
                    <div className="mirror-arm" />
                </div>
                <div className="mirror-r">
                    <div className="mirror-glass" />
                    <div className="mirror-arm mirror-arm-r" />
                </div>
            </div>

            <div className="windshield">
                <div className="windshield-rubber" />
                <div className="windshield-rubber--bottom" />
                <div className="windshield-rubber--side" />
                <div className="windshield-rubber--side windshield-rubber--side--right" />
                <div className="windshield-top" />
                <div className="windshield-bottom" />
            </div>

            <div className="front-parts">
                <div className="wiper">
                    <div className="wiper-blade" />
                    <div className="wiper-arm" />
                    <div className="wiper-attachment" />
                </div>
                <div className="wiper wiper-left">
                    <div className="wiper-blade" />
                    <div className="wiper-arm" />
                    <div className="wiper-attachment" />
                </div>
                <div className="directional">
                    <div className="directional--off" />
                </div>
                <div className="directional directional--right">
                    <div className="directional--off" />
                </div>
                <div className="vw-logo vw-logo--shadow">
                    <span className="vw-logo__v" />
                    <span className="vw-logo__w">
                        <span className="vw-logo__w__leg-l" />
                        <span className="vw-logo__w__leg-r" />
                    </span>
                </div>
                <div className="vw-logo">
                    <span className="vw-logo__v" />
                    <span className="vw-logo__w">
                        <span className="vw-logo__w__leg-l" />
                        <span className="vw-logo__w__leg-r" />
                    </span>
                </div>
                <div className="headlight">
                    <div className="headlight--off">
                        <div className="headlight--off__star" />
                    </div>
                </div>
                <div className="headlight headlight--right">
                    <div className="headlight--off headlight--on--right">
                        <div className="headlight--off__star" />
                    </div>
                </div>
                <div className="bumper">
                    <div className="bumper-top" />
                    <div className="bumper-straight bs-middle" />
                    <div className="bumper-curve bc-1" />
                    <div className="bumper-straight bs-1" />
                    <div className="bumper-curve bc-2" />
                    <div className="bumper-curve bc-3" />
                    <div className="bumper-straight bs-3" />
                    <div className="bumper-curve bc-4" />
                    <div className="bus__body--bottom above-bumper" style={paint} />
                </div>
            </div>

            <div className="underbody">
                <div className="tire" />
                <div className="tire tire--right" />
                <div className="mid-parts">
                    <div className="mid-parts--left" />
                    <div className="mid-parts--middle" />
                    <div className="mid-parts--left mid-parts--right" />
                </div>
                <div className="under-part-1l" />
                <div className="under-part-1l under-part-1r" />
                <div className="under-part-2" />
                <div className="shock-l" />
                <div className="shock-l shock-r" />
                <div className="bar-l" />
                <div className="bar-l bar-r" />
            </div>
        </div>
    );
}
