
undefined4 *
FUN_6f11e410(undefined4 param_1,undefined4 *param_2,undefined4 param_3,undefined4 *param_4,
            undefined4 param_5)

{
  undefined4 *puVar1;
  undefined4 *puVar2;
  int in_ECX;
  
  puVar2 = *(undefined4 **)(in_ECX + 0x38);
  if (puVar2 == (undefined4 *)0x0) {
    puVar2 = (undefined4 *)FUN_6f04d150(0,s___AV__CSiRequest_VCPrBehavior_NI_6fb7f078,0xfffffffe);
  }
  else {
    *(undefined4 *)(in_ECX + 0x38) = *puVar2;
  }
  *(int *)(in_ECX + 0x3c) = *(int *)(in_ECX + 0x3c) + 1;
  puVar1 = puVar2 + 1;
  *puVar1 = 0;
  puVar2[2] = DAT_6fbb81d4;
  puVar2[3] = param_3;
  puVar2[6] = param_5;
  puVar2[7] = param_1;
  puVar2[5] = 0;
  puVar2[4] = in_ECX;
  puVar2[8] = *param_2;
  puVar2[2] = *param_4;
  puVar2[5] = 0x20000;
  FUN_6f032700(puVar1);
  return puVar1;
}

