
void FUN_6f0f8110(int *param_1,undefined4 *param_2)

{
  uint uVar1;
  undefined4 uVar2;
  
  uVar1 = FUN_6f0f5460(*param_1,param_1[1],2,4);
  if ((uVar1 & 0xc07) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  *param_2 = uVar2;
  if ((uVar1 & 6) == 0) {
    uVar2 = FUN_6f0f4250(*param_1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[1] = uVar2;
  if ((uVar1 & 0x3e) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[2] = uVar2;
  if ((uVar1 & 0xc00) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1]);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[3] = uVar2;
  if ((uVar1 & 0x30) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1]);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[4] = uVar2;
  if ((uVar1 & 0xf80) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1] + 1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[5] = uVar2;
  if ((uVar1 & 0x180) == 0) {
    uVar2 = FUN_6f0f4250(*param_1,param_1[1] + 1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[6] = uVar2;
  if ((uVar1 & 0x1f0) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1] + 1);
    param_2[7] = uVar2;
    return;
  }
  param_2[7] = 0xffffffff;
  return;
}

