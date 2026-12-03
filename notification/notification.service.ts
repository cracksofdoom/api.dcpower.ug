import { Injectable } from '@nestjs/common';
import { EntityManager } from '@mikro-orm/core';
import { User } from '../user/user.entity';
import { NOTIFICATION_TEMPLATES } from './templates';
import { EmailService } from '../auth/email.service';
import { AppLogger } from 'src/core/logger/logger.service';
import envars from 'src/config/env-vars';
import { formatPhone } from 'src/shared/phone.util';
import { SmsService, SmsMessage } from 'src/modules/notification/sms.service';

/**
 * Service for creating notifications for users.
 */
@Injectable()
export class NotificationService {
	constructor(
		private readonly em: EntityManager,
		private readonly emailService: EmailService,
		private readonly logger: AppLogger,
		private readonly smsService: SmsService,
	) { }

	/**
	 * Send an email notification using a template.
	 */
	async sendEmailNotification(
		userOrEmail: User | string,
		templateKey: keyof typeof NOTIFICATION_TEMPLATES,
		variables: Record<string, any>
	): Promise<void> {
		const email = typeof userOrEmail === 'string' ? userOrEmail : userOrEmail.email;
		this.logger.logInfo( `[NotificationService] Sending email notification to: ${email}, template: ${templateKey}` );
		if ( !email ) {
			this.logger.logWarning( `[NotificationService] No email found for user: ${userOrEmail}` );
			return;
		}
		await this.emailService.sendNotificationEmail( email, templateKey, variables );
	}

	/**
	 * Render a template with variables.
	 */
	renderTemplate( template: string, variables: Record<string, any> ): string {
		this.logger.logInfo( `[NotificationService] Rendering template with variables: ${JSON.stringify( variables )}` );
		return template.replace( /{{\s*(\w+)\s*}}/g, ( _, key ) => variables[key] ?? '' );
	}

	/**
	 * Send an SMS notification using a template.
	 */
	async sendSmsNotification(
		userOrPhone: User | string,
		templateKey: keyof typeof NOTIFICATION_TEMPLATES,
		variables: Record<string, any>
	): Promise<void> {
		const phone = typeof userOrPhone === 'string' ? userOrPhone : userOrPhone.phone;
		const templateObj = NOTIFICATION_TEMPLATES[templateKey];
		let message: string | undefined;
		if ( templateObj ) {
			if ( 'sms' in templateObj && typeof templateObj.sms === 'function' ) {
				message = templateObj.sms( variables );
			} else if ( typeof templateObj.text === 'function' ) {
				message = templateObj.text( variables );
			}
		}
		if ( !message ) {
			this.logger.logWarning( `[NotificationService] No SMS (sms/text) template found for key: ${templateKey}` );
			return;
		}
		const sms: SmsMessage = {
			number: formatPhone( phone ),
			message,
			senderid: envars.SMS_SENDER_ID,
		};
		const result = await this.smsService.sendSingleSms( sms );
		if ( result.Status !== 'OK' ) {
			this.logger.logWarning( `[NotificationService] SMS sending failed: ${result.Message}` );
		} else {
			this.logger.logInfo( `[NotificationService] SMS sent to ${phone}` );
		}
	}

	/**
	 * Send a notification via the specified channel (email or sms).
	 */
	async sendNotification(
		userOrContact: User | string,
		templateKey: keyof typeof NOTIFICATION_TEMPLATES,
		variables: Record<string, any>,
		channel: 'email' | 'sms' = 'email'
	): Promise<void> {
		const contact = typeof userOrContact === 'string' ? userOrContact : ( channel === 'sms' ? userOrContact.phone : userOrContact.email );
		this.logger.logInfo( `[NotificationService] Sending notification to: ${contact}, channel: ${channel}, template: ${templateKey}` );
		if ( channel === 'sms' ) {
			await this.sendSmsNotification( userOrContact, templateKey, variables );
		} else {
			await this.sendEmailNotification( userOrContact, templateKey, variables );
		}
	}

	/**
	 * Send an OTP SMS to a phone number.
	 */
	async sendOtpSms( phone: string, otp: string ): Promise<void> {
		const message = `Your verification code is: ${otp}`;
		const sms: SmsMessage = {
			number: formatPhone( phone ),
			message,
			senderid: envars.SMS_SENDER_ID,
		};
		const result = await this.smsService.sendSingleSms( sms );
		if ( result.Status !== 'OK' ) {
			this.logger.logWarning( `[NotificationService] OTP SMS sending failed: ${result.Message}` );
		} else {
			this.logger.logInfo( `[NotificationService] OTP SMS sent to ${sms.number}` );
		}
	}

	/**
	 * Send notifications
	 */
	async notify(
		user: User,
		templateKey: keyof typeof NOTIFICATION_TEMPLATES,
		variables: Record<string, any>
	): Promise<void> {
		this.logger.logInfo( `[NotificationService] Notifying user: ${user.email}, template: ${templateKey}` );
		await this.sendEmailNotification( user, templateKey, variables );
	}
}
