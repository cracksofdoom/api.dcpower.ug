import { Module } from '@nestjs/common';
import { NotificationService } from './notification.service';
import { SmsService } from './sms.service';
import { EmailService } from 'src/modules/auth/email.service';
import { AppLogger } from 'src/core/logger/logger.service';

@Module( {
	imports: [],
	providers: [NotificationService, SmsService, EmailService, AppLogger],
	exports: [NotificationService, SmsService],
} )
export class NotificationModule { }
