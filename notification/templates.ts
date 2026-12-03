const EMAIL_STYLES = `
  <style>
    @import url('https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap');

    * {
      margin: 0;
      padding: 0;
      box-sizing: border-box;
    }

    body {
      font-family: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
      line-height: 1.6;
      color: #1f2937;
      background-color:rgb(255, 255, 255);
    }

    .email-container {
      max-width: 600px;
      margin: 0 auto;
      background: white;
      border-radius: 12px;
      box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.1);
      overflow: hidden;
    }

    .header {
      background: linear-gradient(135deg, #3b82f6 0%, #1d4ed8 100%);
      padding: 32px 24px;
      text-align: center;
    }

    .header h1 {
      color: white;
      font-size: 24px;
      font-weight: 700;
      margin-bottom: 8px;
    }

    .header p {
      color: #bfdbfe;
      font-size: 14px;
    }

    .content {
      padding: 32px 24px;
    }

    .message-title {
      font-size: 20px;
      font-weight: 600;
      color: #111827;
      margin-bottom: 16px;
    }

    .message-body {
      font-size: 16px;
      color: #4b5563;
      line-height: 1.7;
      margin-bottom: 24px;
    }

    .highlight {
      color: #3b82f6;
      font-weight: 600;
    }

    .badge {
      display: inline-block;
      padding: 4px 12px;
      background: #dbeafe;
      color: #1e40af;
      border-radius: 6px;
      font-size: 14px;
      font-weight: 500;
    }

    .otp-code {
      background: #f3f4f6;
      border: 2px dashed #d1d5db;
      border-radius: 8px;
      padding: 20px;
      text-align: center;
      margin: 20px 0;
    }

    .otp-code .code {
      font-size: 32px;
      font-weight: 700;
      color: #3b82f6;
      letter-spacing: 8px;
      font-family: 'Courier New', monospace;
    }

    .info-box {
      background: #f0f9ff;
      border-left: 4px solid #3b82f6;
      padding: 16px;
      border-radius: 6px;
      margin: 20px 0;
    }

    .warning-box {
      background: #fef3c7;
      border-left: 4px solid #f59e0b;
      padding: 16px;
      border-radius: 6px;
      margin: 20px 0;
    }

    .success-box {
      background: #f0fdf4;
      border-left: 4px solid #10b981;
      padding: 16px;
      border-radius: 6px;
      margin: 20px 0;
    }

    .button {
      display: inline-block;
      padding: 12px 24px;
      background: #3b82f6;
      color: #fff;
      text-decoration: none;
      border-radius: 8px;
      font-weight: 500;
      margin: 16px 0;
      transition: background 0.2s;
    }

    .button:hover {
      background: #2563eb;
    }

    .footer {
      background: #f9fafb;
      padding: 24px;
      text-align: center;
      border-top: 1px solid #e5e7eb;
    }

    .footer p {
      color: #6b7280;
      font-size: 14px;
      margin-bottom: 8px;
    }

    .footer a {
      color: #3b82f6;
      text-decoration: none;
    }

    .dispute-details {
      background: #f9fafb;
      padding: 16px;
      border-radius: 8px;
      margin: 16px 0;
    }

    .dispute-details h4 {
      color: #374151;
      font-size: 14px;
      font-weight: 600;
      margin-bottom: 8px;
    }

    .dispute-details p {
      color: #6b7280;
      font-size: 14px;
      margin-bottom: 4px;
    }

    .rating {
      display: inline-flex;
      align-items: center;
      gap: 4px;
      color: #f59e0b;
    }

    @media (max-width: 600px) {
      .email-container {
        margin: 0;
        border-radius: 0;
      }

      .header, .content, .footer {
        padding: 24px 16px;
      }

      .message-title {
        font-size: 18px;
      }

      .message-body {
        font-size: 15px;
      }
    }
  </style>
`;

const createEmailTemplate = (
	title: string,
	content: string,
	type: 'info' | 'success' | 'warning' | 'default' = 'default'
) => {
	const getHeaderColor = () => {
		switch (type) {
			case 'success':
				return 'linear-gradient(135deg, #10b981 0%, #059669 100%)';
			case 'warning':
				return 'linear-gradient(135deg, #f59e0b 0%, #d97706 100%)';
			case 'info':
				return 'linear-gradient(135deg, #06b6d4 0%, #0891b2 100%)';
			default:
				return 'linear-gradient(135deg, #3b82f6 0%, #1d4ed8 100%)';
		}
	};

	return `
    <!DOCTYPE html>
    <html lang="en">
    <head>
      <meta charset="UTF-8">
      <meta name="viewport" content="width=device-width, initial-scale=1.0">
      <title>${title}</title>
      ${EMAIL_STYLES}
    </head>
    <body>
      <div class="email-container">
        <div class="header" style="background: ${getHeaderColor()}">
          <h1>Abunzi ODR</h1>
          <p>Online Dispute Resolution Platform</p>
        </div>
        <div class="content">
          ${content}
        </div>
        <div class="footer">
          <p>© 2025 Abunzi ODR. All rights reserved.</p>
          <p>Need help? <a href="mailto:support@abunzi.com">Contact Support</a></p>
        </div>
      </div>
    </body>
    </html>
  `;
};

export const NOTIFICATION_TEMPLATES = {
	// User registration and verification
	userRegistered: {
		subject: 'Welcome to Abunzi ODR!',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Welcome to Abunzi ODR',
				`
        <h2 class="message-title">Welcome to Abunzi ODR, ${vars.firstname}!</h2>
        <div class="message-body">
          <p>Your account has been created successfully. To get started, please verify your email address to activate your account.</p>

          <div class="info-box">
            <h4>What's next?</h4>
            <p>• Check your email for a verification link</p>
            <p>• Complete your profile setup</p>
            <p>• Explore our dispute resolution services</p>
          </div>

          <p>Thank you for choosing Abunzi ODR for your dispute resolution needs.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Welcome, ${vars.firstname}! Your account has been created. Please verify your email to activate your account. Thank you for joining Abunzi ODR.`,
		sms: (vars: Record<string, any>) =>
			`Welcome to Abunzi ODR, ${vars.firstname}! Please verify your phone and email to activate your account.`,
	},

	emailVerified: {
		subject: 'Your Abunzi Account is Verified',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Account Verified',
				`
        <h2 class="message-title">Account Verified Successfully!</h2>
        <div class="message-body">
          <p>Hi <span class="highlight">${vars.firstname}</span>,</p>

          <div class="success-box">
            <p>Your Abunzi account is now verified and fully active. You can now access all platform features.</p>
          </div>

          <p>Start using our services to resolve disputes efficiently and professionally.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Hi ${vars.firstname}, your Abunzi account is now verified and active.`,
	},

	mediatorVerified: {
		subject: 'Mediator Account Verified',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediator Account Verified',
				`
        <h2 class="message-title">Mediator Account Activated</h2>
        <div class="message-body">
          <p>Hi <span class="highlight">${vars.firstname}</span>,</p>

          <div class="success-box">
            <p>Your mediator account has been verified and is now active. You can start accepting mediation disputes.</p>
          </div>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Hi ${vars.firstname}, your mediator account is now verified and active.`,
	},

	arbitratorVerified: {
		subject: 'Arbitrator Account Verified',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Arbitrator Account Verified',
				`
        <h2 class="message-title">Arbitrator Account Activated</h2>
        <div class="message-body">
          <p>Hi <span class="highlight">${vars.firstname}</span>,</p>

          <div class="success-box">
            <p>Your arbitrator account has been verified and is now active. You can start accepting arbitration disputes.</p>
          </div>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Hi ${vars.firstname}, your arbitrator account is now verified and active.`,
	},

	// Dispute events (was dispute events)
	disputeCreated: {
		subject: 'New Dispute Submitted',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Dispute Submitted',
				`
        <h2 class="message-title">Dispute Submitted Successfully</h2>
        <div class="message-body">
          <p>Your dispute has been submitted and is being processed.</p>

          <div class="dispute-details">
            <h4>Dispute Details</h4>
            <p><strong>Title:</strong> ${vars.title}</p>
            <p><strong>Status:</strong> <span class="badge">Under Review</span></p>
          </div>

          <div class="info-box">
            <p>We'll review your dispute and assign an appropriate mediator or arbitrator within 24 hours.</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`Your dispute "${vars.title}" has been submitted and is being processed.`,
	},

	disputeAssigned: {
		subject: 'Dispute Assigned to You',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Dispute Assignment',
				`
        <h2 class="message-title">New Dispute Assignment</h2>
        <div class="message-body">
          <p>You have been assigned to a new dispute as a <span class="highlight">${vars.role}</span>.</p>

          <div class="dispute-details">
            <h4>Dispute Information</h4>
            <p><strong>Dispute Title:</strong> ${vars.title}</p>
            <p><strong>Your Role:</strong> <span class="badge">${vars.role}</span></p>
          </div>

          <p>Please review the dispute details and prepare for the dispute resolution process.</p>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`You have been assigned to the dispute "${vars.title}" as a ${vars.role}.`,
	},

	disputeClosed: {
		subject: 'Dispute Closed',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Dispute Closed',
				`
        <h2 class="message-title">Dispute Resolution Complete</h2>
        <div class="message-body">
          <p>Your dispute has been successfully resolved and closed.</p>

          <div class="dispute-details">
            <h4>Dispute Summary</h4>
            <p><strong>Dispute Title:</strong> ${vars.title}</p>
            <p><strong>Status:</strong> <span class="badge">Closed</span></p>
          </div>

          <div class="success-box">
            <p>Thank you for using Abunzi ODR. We hope the resolution process met your expectations.</p>
          </div>

          <p>Please consider leaving a review to help us improve our services.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`The dispute "${vars.title}" has been closed. Thank you for using Abunzi ODR.`,
	},

	// Reviews
	mediatorReviewed: {
		subject: 'New Mediator Review',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'New Review Received',
				`
        <h2 class="message-title">You Received a New Review</h2>
        <div class="message-body">
          <p>A client has left a review for your mediation services:</p>

          <div class="dispute-details">
            <h4>Review Details</h4>
            <p><strong>Rating:</strong> <span class="rating">${'★'.repeat(vars.rating)}${'☆'.repeat(5 - vars.rating)}</span> ${vars.rating}/5</p>
            ${vars.comment ? `<p><strong>Comment:</strong> "${vars.comment}"</p>` : ''}
          </div>

          <div class="info-box">
            <p>Reviews help build trust and improve your profile visibility on our platform.</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`You received a new review: ${vars.rating} stars. ${vars.comment ? `Comment: ${vars.comment}` : ''}`,
	},

	// Payments
	paymentInitiated: {
		subject: 'Payment Initiated',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Payment Initiated',
				`
        <h2 class="message-title">Payment Process Started</h2>
        <div class="message-body">
          <p>Your payment has been initiated successfully.</p>

          <div class="dispute-details">
            <h4>Payment Details</h4>
            <p><strong>Amount:</strong> ${vars.amount}</p>
            <p><strong>Dispute ID:</strong> ${vars.disputeId}</p>
            <p><strong>Payment Method:</strong> ${vars.method}</p>
            <p><strong>Status:</strong> <span class="badge">Processing</span></p>
          </div>

          <div class="info-box">
            <p>You'll receive a confirmation email once the payment is processed.</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`Your payment of ${vars.amount} for dispute (ID: ${vars.disputeId}) via ${vars.method} has been initiated.`,
	},

	paymentStatusUpdated: {
		subject: 'Payment Status Updated',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Payment Status Update',
				`
        <h2 class="message-title">Payment Status Changed</h2>
        <div class="message-body">
          <p>Your payment status has been updated.</p>

          <div class="dispute-details">
            <h4>Payment Information</h4>
            <p><strong>Payment ID:</strong> ${vars.paymentId}</p>
            <p><strong>New Status:</strong> <span class="badge">${vars.status}</span></p>
          </div>

          <p>If you have any questions about this payment, please contact our support team.</p>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`Your payment (ID: ${vars.paymentId}) status is now: ${vars.status}.`,
	},

	// Mediation events
	mediationScheduled: {
		subject: 'Mediation Mediation Scheduled',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediation Scheduled',
				`
        <h2 class="message-title">Mediation Mediation Scheduled</h2>
        <div class="message-body">
          <p>Your mediation has been scheduled.</p>

          <div class="dispute-details">
            <h4>Mediation Details</h4>
            <p><strong>Mediation ID:</strong> ${vars.mediationId}</p>
            <p><strong>Dispute ID:</strong> ${vars.disputeId}</p>
            <p><strong>Status:</strong> <span class="badge">Scheduled</span></p>
          </div>

          <div class="info-box">
            <p>Please prepare any necessary documents and be ready to participate constructively in the mediation process.</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`Your mediation (Mediation ID: ${vars.mediationId}) for dispute ID ${vars.disputeId} has been scheduled.`,
	},

	// Comments and messages
	commentAdded: {
		subject: 'New Comment on Your Dispute',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'New Comment',
				`
        <h2 class="message-title">New Comment Added</h2>
        <div class="message-body">
          <p>A new comment has been added to your dispute.</p>

          <div class="dispute-details">
            <h4>Comment Details</h4>
            <p><strong>Dispute ID:</strong> ${vars.disputeId}</p>
            <p><strong>Comment:</strong> "${vars.comment}"</p>
          </div>

          <p>Log in to your account to view the full conversation and respond if needed.</p>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) => `Comment on dispute #${vars.disputeId}: ${vars.comment}`,
	},

	// Document management
	documentUploaded: {
		subject: 'New Document Uploaded',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Document Uploaded',
				`
        <h2 class="message-title">New Document Available</h2>
        <div class="message-body">
          <p>A new document has been uploaded to your dispute.</p>

          <div class="dispute-details">
            <h4>Document Details</h4>
            <p><strong>Filename:</strong> ${vars.filename}</p>
            <p><strong>Dispute ID:</strong> ${vars.disputeId}</p>
          </div>

          <p>You can access this document through your dispute dashboard.</p>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`A new document "${vars.filename}" has been uploaded to your dispute (ID: ${vars.disputeId}).`,
	},

	// Generic templates for remaining notifications
	disputeStatusChanged: {
		subject: 'Dispute Status Updated',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Dispute Status Update',
				`
        <h2 class="message-title">Dispute Status Changed</h2>
        <div class="message-body">
          <p>Your dispute status has been updated.</p>

          <div class="dispute-details">
            <h4>Dispute Information</h4>
            <p><strong>Dispute ID:</strong> ${vars.disputeId}</p>
            <p><strong>New Status:</strong> <span class="badge">${vars.status}</span></p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`Your dispute (ID: ${vars.disputeId}) status is now: ${vars.status}.`,
	},

	mediatorProfileUpdated: {
		subject: 'Mediator Profile Updated',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Profile Updated',
				`
        <h2 class="message-title">Profile Updated Successfully</h2>
        <div class="message-body">
          <p>Hi <span class="highlight">${vars.firstname}</span>,</p>

          <div class="success-box">
            <p>Your mediator profile has been updated successfully.</p>
          </div>

          <p>Your updated information will be visible to clients seeking mediation services.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Hi ${vars.firstname}, your mediator profile has been updated.`,
	},

	arbitratorProfileUpdated: {
		subject: 'Arbitrator Profile Updated',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Profile Updated',
				`
        <h2 class="message-title">Profile Updated Successfully</h2>
        <div class="message-body">
          <p>Hi <span class="highlight">${vars.firstname}</span>,</p>

          <div class="success-box">
            <p>Your arbitrator profile has been updated successfully.</p>
          </div>

          <p>Your updated information will be visible to clients seeking arbitration services.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Hi ${vars.firstname}, your arbitrator profile has been updated.`,
	},

	arbitratorReviewed: {
		subject: 'New Arbitrator Review',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'New Review Received',
				`
        <h2 class="message-title">You Received a New Review</h2>
        <div class="message-body">
          <p>A client has left a review for your arbitration services:</p>

          <div class="dispute-details">
            <h4>Review Details</h4>
            <p><strong>Rating:</strong> <span class="rating">${'★'.repeat(vars.rating)}${'☆'.repeat(5 - vars.rating)}</span> ${vars.rating}/5</p>
            ${vars.comment ? `<p><strong>Comment:</strong> "${vars.comment}"</p>` : ''}
          </div>

          <div class="info-box">
            <p>Reviews help build trust and improve your profile visibility on our platform.</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`You received a new review: ${vars.rating} stars. ${vars.comment ? `Comment: ${vars.comment}` : ''}`,
	},

	disputeDeleted: {
		subject: 'Dispute Deleted',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Dispute Deleted',
				`
        <h2 class="message-title">Dispute Deleted</h2>
        <div class="message-body">
          <div class="warning-box">
            <p>Your dispute (ID: <strong>${vars.disputeId}</strong>) has been deleted.</p>
          </div>
          <p>If you believe this was done in error, please contact our support team.</p>
        </div>
      `,
				'warning'
			),
		text: (vars: Record<string, any>) => `Your dispute (ID: ${vars.disputeId}) has been deleted.`,
	},

	commentDeleted: {
		subject: 'Comment Deleted',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Comment Deleted',
				`
        <h2 class="message-title">Comment Removed</h2>
        <div class="message-body">
          <div class="warning-box">
            <p>A comment was deleted from dispute #<strong>${vars.disputeId}</strong>.</p>
          </div>
        </div>
      `,
				'warning'
			),
		text: (vars: Record<string, any>) => `A comment was deleted from dispute #${vars.disputeId}.`,
	},

	attachmentUploaded: {
		subject: 'Attachment Uploaded',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Attachment Uploaded',
				`
        <h2 class="message-title">New Attachment Added</h2>
        <div class="message-body">
          <div class="dispute-details">
            <h4>Attachment Details</h4>
            <p><strong>Filename:</strong> ${vars.filename}</p>
            <p><strong>Dispute ID:</strong> ${vars.disputeId}</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`File: ${vars.filename} uploaded to dispute #${vars.disputeId}.`,
	},

	attachmentDeleted: {
		subject: 'Attachment Deleted',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Attachment Deleted',
				`
        <h2 class="message-title">Attachment Removed</h2>
        <div class="message-body">
          <div class="warning-box">
            <p>File <strong>${vars.filename}</strong> was deleted from dispute #${vars.disputeId}.</p>
          </div>
        </div>
      `,
				'warning'
			),
		text: (vars: Record<string, any>) =>
			`File: ${vars.filename} deleted from dispute #${vars.disputeId}.`,
	},

	documentMetadataUpdated: {
		subject: 'Document Metadata Updated',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Document Updated',
				`
        <h2 class="message-title">Document Metadata Updated</h2>
        <div class="message-body">
          <div class="info-box">
            <p>Metadata for document <strong>${vars.filename}</strong> (ID: ${vars.documentId}) has been updated.</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`Metadata for document ${vars.filename} (ID: ${vars.documentId}) has been updated.`,
	},

	documentDeleted: {
		subject: 'Document Deleted',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Document Deleted',
				`
        <h2 class="message-title">Document Removed</h2>
        <div class="message-body">
          <div class="warning-box">
            <p>Document <strong>${vars.filename}</strong> (ID: ${vars.documentId}) has been deleted.</p>
          </div>
        </div>
      `,
				'warning'
			),
		text: (vars: Record<string, any>) =>
			`Document ${vars.filename} (ID: ${vars.documentId}) has been deleted.`,
	},

	mediationUpdated: {
		subject: 'Mediation Mediation Updated',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediation Updated',
				`
        <h2 class="message-title">Mediation Details Updated</h2>
        <div class="message-body">
          <div class="info-box">
            <p>Your mediation (Mediation ID: <strong>${vars.mediationId}</strong>) has been updated.</p>
          </div>
          <p>Please check your dashboard for the latest mediation information.</p>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`Your mediation (Mediation ID: ${vars.mediationId}) has been updated.`,
	},

	mediationParticipantAdded: {
		subject: 'Added to Mediation Mediation',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediation Participant Added',
				`
        <h2 class="message-title">Added to Mediation Mediation</h2>
        <div class="message-body">
          <div class="info-box">
            <p>You have been added to mediation (Mediation ID: <strong>${vars.mediationId}</strong>).</p>
          </div>
          <p>Please prepare for the upcoming mediation and review any relevant dispute materials.</p>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`You have been added to mediation (Mediation ID: ${vars.mediationId}).`,
	},

	mediationNoteAdded: {
		subject: 'New Note in Mediation Mediation',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediation Note Added',
				`
        <h2 class="message-title">New Mediation Note</h2>
        <div class="message-body">
          <p>A new note was added to your mediation:</p>

          <div class="dispute-details">
            <h4>Mediation Details</h4>
            <p><strong>Mediation ID:</strong> ${vars.mediationId}</p>
            <p><strong>Note:</strong> "${vars.note}"</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`A new note was added to mediation (Mediation ID: ${vars.mediationId}): ${vars.note}`,
	},

	mediationMessageAdded: {
		subject: 'New Message in Mediation Mediation',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediation Message',
				`
        <h2 class="message-title">New Mediation Message</h2>
        <div class="message-body">
          <p>A new message was added to your mediation:</p>

          <div class="dispute-details">
            <h4>Mediation Details</h4>
            <p><strong>Mediation ID:</strong> ${vars.mediationId}</p>
            <p><strong>Message:</strong> "${vars.message}"</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`A new message was added to mediation (Mediation ID: ${vars.mediationId}): ${vars.message}`,
	},

	mediationOutcomeSet: {
		subject: 'Mediation Mediation Outcome Set',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediation Outcome',
				`
        <h2 class="message-title">Mediation Outcome Determined</h2>
        <div class="message-body">
          <div class="success-box">
            <p>The outcome for mediation (Mediation ID: <strong>${vars.mediationId}</strong>) has been set to: <strong>${vars.outcome}</strong>.</p>
          </div>
          <p>This marks an important milestone in your dispute resolution process.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`The outcome for mediation (Mediation ID: ${vars.mediationId}) has been set to: ${vars.outcome}.`,
	},

	mediatorAssigned: {
		subject: 'Mediator Assigned to Dispute',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Mediator Assignment',
				`
        <h2 class="message-title">Mediator Assignment</h2>
        <div class="message-body">
          <div class="info-box">
            <p>You have been assigned as mediator to dispute (ID: <strong>${vars.disputeId}</strong>).</p>
          </div>
          <p>Please review the dispute details and prepare for the mediation process.</p>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`You have been assigned as mediator to dispute (ID: ${vars.disputeId}).`,
	},

	paymentRefunded: {
		subject: 'Payment Refunded',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Payment Refunded',
				`
        <h2 class="message-title">Refund Processed</h2>
        <div class="message-body">
          <div class="success-box">
            <p>Your payment has been refunded successfully.</p>
          </div>

          <div class="dispute-details">
            <h4>Refund Details</h4>
            <p><strong>Payment ID:</strong> ${vars.paymentId}</p>
            <p><strong>Amount:</strong> ${vars.amount}</p>
            <p><strong>Status:</strong> <span class="badge">Refunded</span></p>
          </div>

          <p>The refund should appear in your account within 3-5 business days.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Your payment (ID: ${vars.paymentId}) of amount ${vars.amount} has been refunded.`,
	},
	userVerified: {
		subject: 'User Verified',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'User Verified',
				`
        <h2 class="message-title">User Verified</h2>
        <div class="message-body">
          <p>Your account has been verified.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) => `Your account has been verified.`,
	},
	respondentDisputeNotification: {
		subject: 'Dispute Filed Against You - Action Required',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Dispute Filed Against You',
				`
        <h2 class="message-title">Dispute Filed Against You</h2>
        <div class="message-body">
          <p>Hello <span class="highlight">${vars.respondentName}</span>,</p>

          <div class="warning-box">
            <p>A dispute has been filed against you by <strong>${vars.complainantName}</strong>.</p>
          </div>

          <div class="dispute-details">
            <h4>Dispute Information</h4>
            <p><strong>Title:</strong> ${vars.title}</p>
            <p><strong>Filed by:</strong> ${vars.complainantName}</p>
          </div>

          <div class="info-box">
            <p>You have <strong>24 hours</strong> to respond to this dispute. Click the button below to view the details and take action.</p>
          </div>

          <a href="${vars.invitationUrl}" class="button">View Dispute Details</a>

          <div class="warning-box">
            <p><strong>Important:</strong> This invitation link is valid for 24 hours. If you don't respond within this time, the dispute may proceed without your input.</p>
          </div>
        </div>
      `,
				'warning'
			),
		text: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, a dispute has been filed against you by ${vars.complainantName}. Title: ${vars.title}. Please visit ${vars.invitationUrl} to view details and respond within 24 hours.`,
		sms: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, a dispute has been filed against you by ${vars.complainantName}. Title: ${vars.title}. Visit ${vars.invitationUrl} to respond within 24 hours.`,
	},

	respondentDisputeAccepted: {
		subject: 'Dispute Accepted - Welcome to Abunzi ODR',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Dispute Accepted',
				`
        <h2 class="message-title">Dispute Accepted Successfully</h2>
        <div class="message-body">
          <p>Hello <span class="highlight">${vars.respondentName}</span>,</p>

          <div class="success-box">
            <p>You have successfully accepted the dispute filed against you.</p>
          </div>

          <div class="dispute-details">
            <h4>Dispute Information</h4>
            <p><strong>Title:</strong> ${vars.title}</p>
            <p><strong>Dispute ID:</strong> ${vars.disputeId}</p>
            <p><strong>Status:</strong> <span class="badge">Accepted</span></p>
          </div>

          <div class="info-box">
            <p>You are now a participant in this dispute resolution process. Our team will contact you shortly to discuss next steps.</p>
          </div>

          <p>Thank you for choosing to resolve this matter through Abunzi ODR.</p>
        </div>
      `,
				'success'
			),
		text: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, you have accepted the dispute "${vars.title}" (ID: ${vars.disputeId}). Our team will contact you shortly.`,
		sms: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, you have accepted the dispute "${vars.title}". Our team will contact you shortly.`,
	},
	respondentCommentAdded: {
		sms: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, a new comment was added to the dispute by ${vars.complainantName}. Title: ${vars.title}.`,
		text: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, a new comment was added to the dispute by ${vars.complainantName}. Title: ${vars.title}.`,
	},
	respondentAttachmentUploaded: {
		sms: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, a new attachment was uploaded to the dispute by ${vars.complainantName}. Title: ${vars.title}.`,
		text: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, a new attachment was uploaded to the dispute by ${vars.complainantName}. Title: ${vars.title}.`,
	},
	respondentDisputeDeleted: {
		sms: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, the dispute titled "${vars.title}" has been deleted by ${vars.complainantName}.`,
		text: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, the dispute titled "${vars.title}" has been deleted by ${vars.complainantName}.`,
	},
	respondentDisputeStatusChanged: {
		sms: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, the status of the dispute "${vars.title}" has changed. New status: ${vars.status}.`,
		text: (vars: Record<string, any>) =>
			`Hello ${vars.respondentName}, the status of the dispute "${vars.title}" has changed. New status: ${vars.status}.`,
	},
	respondentCommentDeleted: {
		sms: (
			vars: Record<string, any>
		) => `Hello ${vars.respondentName}, a comment was deleted from the dispute "${vars.title}".
`,
		text: (
			vars: Record<string, any>
		) => `Hello ${vars.respondentName}, a comment was deleted from the dispute "${vars.title}".
`,
	},
	documentShared: {
		subject: 'A Document Has Been Shared With You',
		html: (vars: Record<string, any>) =>
			createEmailTemplate(
				'Document Shared With You',
				`
        <h2 class="message-title">A Document Has Been Shared With You</h2>
        <div class="message-body">
          <p><span class="highlight">${vars.sharerName}</span> has shared a document with you on Abunzi ODR.</p>
          <div class="dispute-details">
            <h4>Document Details</h4>
            <p><strong>Filename:</strong> ${vars.filename}</p>
            <p><strong>Permission:</strong> <span class="badge">${vars.permission}</span></p>
          </div>
          <a href="${vars.url}" class="button">View or Download Document</a>
          <div class="info-box">
            <p>If you have any questions, please contact the sender or support.</p>
          </div>
        </div>
      `,
				'info'
			),
		text: (vars: Record<string, any>) =>
			`${vars.sharerName} has shared a document with you: ${vars.filename}. Permission: ${vars.permission}. Link: ${vars.url}`,
	},
};
