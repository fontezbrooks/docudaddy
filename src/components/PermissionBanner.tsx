interface PermissionBannerProps {
    hasPermission: boolean;
    onRequestPermission: () => void;
    onCheckPermission: () => Promise<boolean>;
}

export function PermissionBanner({
    hasPermission,
    onRequestPermission,
    onCheckPermission,
}: PermissionBannerProps) {
    if (hasPermission) return null;

    return (
        <div className="permission-banner">
            <div className="permission-content">
                <span className="permission-icon">🔒</span>
                <div className="permission-text">
                    <strong>Accessibility Permission Required</strong>
                    <p>
                        DocuDaddy needs Accessibility permission to detect your mouse clicks
                        and automatically capture screenshots. Without this, you'll need to
                        manually click "Capture Step" for each action.
                    </p>
                </div>
                <div className="permission-actions">
                    <button
                        className="btn-permission"
                        onClick={onRequestPermission}
                    >
                        Open System Preferences
                    </button>
                    <button
                        className="btn-check"
                        onClick={async () => {
                            const granted = await onCheckPermission();
                            if (granted) {
                                // Permission was granted, component will hide itself
                            }
                        }}
                    >
                        I've Granted Permission
                    </button>
                </div>
            </div>
        </div>
    );
}
