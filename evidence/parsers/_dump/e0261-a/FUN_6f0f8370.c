
void FUN_6f0f8370(int *param_1,undefined4 *param_2)

{
  uint uVar1;
  undefined4 uVar2;
  
  uVar1 = FUN_6f0f5460(*param_1,param_1[1],3,6);
  if ((uVar1 & 0xf001f) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  *param_2 = uVar2;
  if ((uVar1 & 0x1e) == 0) {
    uVar2 = FUN_6f0f4250(*param_1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[1] = uVar2;
  if ((uVar1 & 0x3fe) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[2] = uVar2;
  if ((uVar1 & 0xf0000) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1]);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[3] = uVar2;
  if ((uVar1 & 0x3c0) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1]);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[4] = uVar2;
  if ((uVar1 & 0xff800) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1] + 1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[5] = uVar2;
  if ((uVar1 & 0x7800) == 0) {
    uVar2 = FUN_6f0f4250(*param_1,param_1[1] + 1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[6] = uVar2;
  if ((uVar1 & 0x7fc0) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1] + 1);
    param_2[7] = uVar2;
    return;
  }
  param_2[7] = 0xffffffff;
  return;
}

